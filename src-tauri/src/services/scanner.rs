use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use rusqlite::Connection;

use crate::db::queries::games;
use crate::error::{AppError, AppResult};
use crate::models::game::NewGameInput;
use crate::models::scanner::{DetectedGameCandidate, ImportCandidateInput, ImportSummary};

const IGNORED_DIR_NAMES: &[&str] = &[
    "_commonredist",
    "commonredist",
    "redist",
    "directx",
    "dotnet",
    "vcredist",
    "support",
    "crashreport",
    "crashhandler",
    "easyanticheat",
    "battleye",
    "__pycache__",
    "node_modules",
    ".git",
    "logs",
    "temp",
    "cache",
    "dlc",
    "soundtrack",
    "ost",
    "artbook",
    "bonus",
];

const IGNORED_EXE_KEYWORDS: &[&str] = &[
    "unins",
    "uninstall",
    "setup",
    "install",
    "vcredist",
    "dxsetup",
    "prereq",
    "redist",
    "crashhandler",
    "crashreport",
    "bugreport",
    "unitycrashhandler",
    "ue4prereq",
    "ueprereq",
    "easyanticheat",
    "battleye",
    "updater",
    "patcher",
    "helper",
    "cefprocess",
    "webhelper",
    "configtool",
    "settings",
    "register",
    "activation",
    "dotnet",
    "physx",
    "openal",
    "vc_redist",
];

const MAX_SCAN_DEPTH: usize = 3;
const MAX_SIZE_WALK_DEPTH: usize = 6;
const MAX_SIZE_WALK_FILES: usize = 25_000;

pub fn is_candidate_executable(path: &Path) -> bool {
    let Some(ext) = path.extension().and_then(|e| e.to_str()) else {
        return false;
    };
    let ext_lower = ext.to_lowercase();
    if !matches!(ext_lower.as_str(), "exe" | "appimage" | "sh") {
        return false;
    }

    let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
        return false;
    };
    let stem_lower = stem.to_lowercase();
    !IGNORED_EXE_KEYWORDS
        .iter()
        .any(|kw| stem_lower.contains(kw))
}

const NOISE_TITLE_TOKENS: &[&str] = &[
    "repack", "fitgirl", "dodi", "codex", "rune", "skidrow", "plaza", "elamigos", "gog",
    "portable", "win64", "win32", "x64", "x86", "shipping", "build", "crack", "setup",
];

pub fn clean_title_from_name(raw: &str) -> String {
    // Strip bracketed [...] and parenthesized (...) release tags
    let mut stripped = String::with_capacity(raw.len());
    let mut depth_sq = 0usize;
    let mut depth_pa = 0usize;
    for ch in raw.chars() {
        match ch {
            '[' => depth_sq += 1,
            ']' => depth_sq = depth_sq.saturating_sub(1),
            '(' => depth_pa += 1,
            ')' => depth_pa = depth_pa.saturating_sub(1),
            _ if depth_sq == 0 && depth_pa == 0 => stripped.push(ch),
            _ => {}
        }
    }

    // Split CamelCase boundaries (e.g. "HollowKnight" -> "Hollow Knight")
    let mut decameled = String::with_capacity(stripped.len() + 8);
    let chars: Vec<char> = stripped.chars().collect();
    for i in 0..chars.len() {
        let c = chars[i];
        if i > 0 && c.is_uppercase() && chars[i - 1].is_lowercase() {
            decameled.push(' ');
        }
        decameled.push(c);
    }

    let normalized = decameled
        .replace(['_', '.', '-'], " ")
        .replace("Win64 Shipping", "")
        .replace("Win32 Shipping", "");

    let mut tokens = Vec::new();
    for tok in normalized.split_whitespace() {
        let lower = tok.to_lowercase();
        if NOISE_TITLE_TOKENS.contains(&lower.as_str()) {
            break;
        }
        // Stop at version tokens like "v1", "v10", "v2024"
        if lower.starts_with('v')
            && lower.len() >= 2
            && lower[1..].chars().all(|c| c.is_ascii_digit())
        {
            break;
        }
        tokens.push(tok);
    }

    tokens.join(" ")
}

pub fn calculate_dir_size_bytes(root: &Path) -> i64 {
    let mut total: u64 = 0;
    let mut visited_files: usize = 0;
    let mut stack: Vec<(PathBuf, usize)> = vec![(root.to_path_buf(), 0)];

    while let Some((dir, depth)) = stack.pop() {
        if depth > MAX_SIZE_WALK_DEPTH || visited_files >= MAX_SIZE_WALK_FILES {
            continue;
        }
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            if visited_files >= MAX_SIZE_WALK_FILES {
                break;
            }
            let Ok(meta) = entry.metadata() else {
                continue;
            };
            if meta.file_type().is_symlink() {
                continue;
            }
            if meta.is_file() {
                total = total.saturating_add(meta.len());
                visited_files += 1;
            } else if meta.is_dir() {
                stack.push((entry.path(), depth + 1));
            }
        }
    }

    i64::try_from(total).unwrap_or(i64::MAX)
}

pub fn scan_directory_for_games(
    conn: &Connection,
    root: &Path,
    platform_hint: &str,
    recursive: bool,
) -> AppResult<Vec<DetectedGameCandidate>> {
    if !root.exists() || !root.is_dir() {
        return Err(AppError::NotFound(format!(
            "scan directory does not exist: {}",
            root.display()
        )));
    }

    let (existing_exes, existing_titles) = load_existing_index(conn)?;
    let mut candidates = Vec::new();
    let mut seen_exes: HashSet<String> = HashSet::new();

    if recursive {
        // Treat each immediate subdirectory as a potential game root, plus check root directly
        let Ok(entries) = fs::read_dir(root) else {
            return Ok(candidates);
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let Ok(meta) = entry.metadata() else {
                continue;
            };
            if meta.file_type().is_symlink() {
                continue;
            }

            if meta.is_dir() {
                let dir_name = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or_default();
                if is_ignored_dir(dir_name) {
                    continue;
                }
                if let Some(best_exe) = pick_best_executable_in_folder(&path, MAX_SCAN_DEPTH) {
                    if let Some(candidate) = build_candidate(
                        &best_exe,
                        &path,
                        platform_hint,
                        &existing_exes,
                        &existing_titles,
                        &mut seen_exes,
                    ) {
                        candidates.push(candidate);
                    }
                }
            } else if meta.is_file() && is_candidate_executable(&path) {
                if let Some(candidate) = build_candidate(
                    &path,
                    root,
                    platform_hint,
                    &existing_exes,
                    &existing_titles,
                    &mut seen_exes,
                ) {
                    candidates.push(candidate);
                }
            }
        }
    } else if let Ok(entries) = fs::read_dir(root) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() && is_candidate_executable(&path) {
                if let Some(candidate) = build_candidate(
                    &path,
                    root,
                    platform_hint,
                    &existing_exes,
                    &existing_titles,
                    &mut seen_exes,
                ) {
                    candidates.push(candidate);
                }
            }
        }
    }

    candidates.sort_by(|a, b| {
        a.suggested_title
            .to_lowercase()
            .cmp(&b.suggested_title.to_lowercase())
    });

    Ok(candidates)
}

pub fn import_candidates(
    conn: &Connection,
    items: &[ImportCandidateInput],
) -> AppResult<ImportSummary> {
    let mut summary = ImportSummary {
        imported_count: 0,
        skipped_duplicates: 0,
        errors: Vec::new(),
        imported_game_ids: Vec::new(),
    };

    for item in items {
        let input = NewGameInput {
            title: item.title.clone(),
            platform: item.platform.clone(),
            platform_app_id: None,
            executable_path: Some(item.executable_path.clone()),
            install_dir: Some(item.install_dir.clone()),
            launch_args: None,
            emulator_profile_id: None,
            rom_path: None,
            launch_uri: None,
            game_size_bytes: Some(item.size_bytes),
            description: None,
            developer: None,
            publisher: None,
            release_date: None,
            release_year: None,
            genres: None,
            game_version: None,
            save_game_dir: None,
            cover_path: None,
            banner_path: None,
            logo_path: None,
        };

        match games::insert_game(conn, &input) {
            Ok(created) => {
                summary.imported_count += 1;
                summary.imported_game_ids.push(created.id);
            }
            Err(AppError::Validation(msg)) if msg.contains("duplicate game detected") => {
                summary.skipped_duplicates += 1;
            }
            Err(err) => {
                summary.errors.push(format!("{}: {}", item.title, err));
            }
        }
    }

    Ok(summary)
}

pub fn import_executable_paths(
    conn: &Connection,
    paths: &[String],
    platform: &str,
) -> AppResult<ImportSummary> {
    let mut candidates = Vec::new();
    for raw in paths {
        let path = PathBuf::from(raw.trim());
        if !path.is_file() {
            continue;
        }
        let install_dir = path
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| path.clone());
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("Local Game");
        let title = clean_title_from_name(stem);
        let size_bytes = calculate_dir_size_bytes(&install_dir);
        candidates.push(ImportCandidateInput {
            title: if title.is_empty() {
                stem.to_string()
            } else {
                title
            },
            executable_path: path.display().to_string(),
            install_dir: install_dir.display().to_string(),
            platform: platform.to_string(),
            size_bytes,
        });
    }

    import_candidates(conn, &candidates)
}

fn is_ignored_dir(name: &str) -> bool {
    let lower = name.to_lowercase();
    IGNORED_DIR_NAMES.iter().any(|bad| lower == *bad)
}

pub fn pick_best_executable_in_folder(game_root: &Path, max_depth: usize) -> Option<PathBuf> {
    let folder_name = game_root
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or_default()
        .to_lowercase();

    let mut stack = vec![(game_root.to_path_buf(), 0usize)];
    let mut scored: Vec<(i64, PathBuf)> = Vec::new();

    while let Some((dir, depth)) = stack.pop() {
        if depth > max_depth {
            continue;
        }
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let Ok(meta) = entry.metadata() else {
                continue;
            };
            if meta.file_type().is_symlink() {
                continue;
            }
            if meta.is_dir() {
                let name = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or_default();
                if !is_ignored_dir(name) {
                    stack.push((path, depth + 1));
                }
            } else if meta.is_file() && is_candidate_executable(&path) {
                let stem = path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or_default()
                    .to_lowercase();

                let mut score: i64 = 0;
                // Prefer shallower depth (root of game folder beats nested Binaries/Win64)
                score += (max_depth as i64 - depth as i64) * 30;
                // Prefer exe matching folder name
                if !folder_name.is_empty()
                    && (stem == folder_name
                        || folder_name.contains(&stem)
                        || stem.contains(&folder_name))
                {
                    score += 60;
                }
                // Prefer Unreal Engine shipping binaries when nested in Binaries/Win64
                if stem.contains("shipping") {
                    score += 45;
                }
                // Slightly penalize launcher-named exes when another main binary exists
                if stem.contains("launcher") {
                    score -= 25;
                }
                // Larger binaries are usually the main game engine rather than tiny stubs
                let size_mb = (meta.len() / (1024 * 1024)) as i64;
                score += size_mb.min(50);

                scored.push((score, path));
            }
        }
    }

    scored.sort_by_key(|a| std::cmp::Reverse(a.0));
    scored.into_iter().next().map(|(_, p)| p)
}

fn build_candidate(
    exe_path: &Path,
    install_dir: &Path,
    platform_hint: &str,
    existing_exes: &HashMap<String, String>,
    existing_titles: &HashMap<String, String>,
    seen_exes: &mut HashSet<String>,
) -> Option<DetectedGameCandidate> {
    let exe_str = exe_path.display().to_string();
    let exe_key = exe_str.to_lowercase();
    if !seen_exes.insert(exe_key.clone()) {
        return None;
    }

    // Prefer folder name for clean title if exe is inside its own subfolder
    let raw_title = if install_dir.file_name().is_some()
        && exe_path.parent() != Some(install_dir.parent().unwrap_or(install_dir))
    {
        install_dir
            .file_name()
            .and_then(|s| s.to_str())
            .or_else(|| exe_path.file_stem().and_then(|s| s.to_str()))
            .unwrap_or("Local Game")
    } else {
        exe_path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("Local Game")
    };

    let suggested_title = clean_title_from_name(raw_title);
    let title_final = if suggested_title.is_empty() {
        raw_title.to_string()
    } else {
        suggested_title
    };

    let (already_imported, duplicate_reason) =
        if let Some(existing_title) = existing_exes.get(&exe_key) {
            (
                true,
                Some(format!("Executable already linked to '{existing_title}'")),
            )
        } else if let Some(existing_title) = existing_titles.get(&title_final.to_lowercase()) {
            (
                false,
                Some(format!(
                    "Similar title already in library: '{existing_title}'"
                )),
            )
        } else {
            (false, None)
        };

    let size_bytes = calculate_dir_size_bytes(install_dir);

    Some(DetectedGameCandidate {
        suggested_title: title_final,
        executable_path: exe_str,
        install_dir: install_dir.display().to_string(),
        platform: platform_hint.to_string(),
        size_bytes,
        already_imported,
        duplicate_reason,
    })
}

fn load_existing_index(
    conn: &Connection,
) -> AppResult<(HashMap<String, String>, HashMap<String, String>)> {
    let mut exes = HashMap::new();
    let mut titles = HashMap::new();

    let mut stmt = conn.prepare("SELECT title, executable_path FROM games")?;
    let rows = stmt.query_map([], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, Option<String>>(1)?))
    })?;

    for row in rows {
        let (title, exe_opt) = row?;
        titles.insert(title.to_lowercase(), title.clone());
        if let Some(exe) = exe_opt {
            exes.insert(exe.to_lowercase(), title);
        }
    }

    Ok((exes, titles))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::Database;
    use tempfile::tempdir;

    #[test]
    fn cleans_local_folder_and_exe_names_into_real_game_titles() {
        assert_eq!(
            clean_title_from_name("Hollow.Knight.v1.5.78.FitGirl.Repack"),
            "Hollow Knight"
        );
        assert_eq!(
            clean_title_from_name("HollowKnight_Win64-Shipping"),
            "Hollow Knight"
        );
        assert_eq!(
            clean_title_from_name("Cyberpunk_2077_[GOG]_(v2.1)_x64"),
            "Cyberpunk 2077"
        );
    }

    #[test]
    fn scanner_filters_junk_exes_ranks_main_binary_and_detects_duplicates() {
        let dir = tempdir().expect("tempdir");
        let game_dir = dir.path().join("Neon_Drifter");
        let redist_dir = game_dir.join("_CommonRedist");
        fs::create_dir_all(&redist_dir).expect("mkdir");

        // Create junk executables and main executable
        fs::write(game_dir.join("unins000.exe"), vec![0u8; 4096]).expect("write unins");
        fs::write(game_dir.join("UnityCrashHandler64.exe"), vec![0u8; 4096]).expect("write crash");
        fs::write(redist_dir.join("vcredist_x64.exe"), vec![0u8; 8192]).expect("write redist");
        fs::write(game_dir.join("NeonDrifter.exe"), vec![0u8; 65536]).expect("write main");

        let db = Database::open_in_memory().expect("db");

        let found = db
            .with_conn(|conn| scan_directory_for_games(conn, dir.path(), "local", true))
            .expect("scan");

        assert_eq!(found.len(), 1);
        assert_eq!(found[0].suggested_title, "Neon Drifter");
        assert!(found[0].executable_path.ends_with("NeonDrifter.exe"));
        assert!(!found[0].already_imported);
        assert!(found[0].size_bytes >= 65536);

        let import_res = db
            .with_conn(|conn| {
                import_candidates(
                    conn,
                    &[ImportCandidateInput {
                        title: found[0].suggested_title.clone(),
                        executable_path: found[0].executable_path.clone(),
                        install_dir: found[0].install_dir.clone(),
                        platform: found[0].platform.clone(),
                        size_bytes: found[0].size_bytes,
                    }],
                )
            })
            .expect("import");
        assert_eq!(import_res.imported_count, 1);

        // Re-scanning detects duplicate automatically
        let rescan = db
            .with_conn(|conn| scan_directory_for_games(conn, dir.path(), "local", true))
            .expect("rescan");
        assert_eq!(rescan.len(), 1);
        assert!(rescan[0].already_imported);
        assert!(rescan[0].duplicate_reason.is_some());
    }
}
