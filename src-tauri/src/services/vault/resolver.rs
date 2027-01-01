use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::Deserialize;

use crate::db::queries::games::get_game_detail;
use crate::db::Database;
use crate::error::AppResult;
use crate::models::vault::ResolvedSavePathCandidate;

#[derive(Debug, Clone)]
pub struct EnvPathMap {
    pub userprofile: Option<String>,
    pub appdata: Option<String>,
    pub localappdata: Option<String>,
    pub documents: Option<String>,
    pub install_dir: Option<String>,
}

impl EnvPathMap {
    pub fn from_system(install_dir: Option<String>) -> Self {
        let userprofile = std::env::var("USERPROFILE")
            .ok()
            .or_else(|| std::env::var("HOME").ok());
        let appdata = std::env::var("APPDATA").ok();
        let localappdata = std::env::var("LOCALAPPDATA").ok();
        let documents = userprofile
            .as_ref()
            .map(|u| Path::new(u).join("Documents").to_string_lossy().to_string());
        Self {
            userprofile,
            appdata,
            localappdata,
            documents,
            install_dir,
        }
    }
}

#[derive(Debug, Deserialize)]
struct PcgwParseEnvelope {
    parse: Option<PcgwParseBody>,
}

#[derive(Debug, Deserialize)]
struct PcgwParseBody {
    wikitext: Option<serde_json::Value>,
}

pub async fn resolve_save_paths_for_game(
    db: &Database,
    game_id: &str,
    include_pcgamingwiki: bool,
) -> AppResult<Vec<ResolvedSavePathCandidate>> {
    let game = db.with_conn(|conn| get_game_detail(conn, game_id))?;
    let env = EnvPathMap::from_system(game.install_dir.clone());
    let mut candidates = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();

    let mut push_candidate = |path: String, source: &str, note: String| {
        let clean = path.trim().trim_end_matches(['\\', '/']).to_string();
        if clean.is_empty() {
            return;
        }
        let key = clean.to_lowercase();
        if seen.insert(key) {
            let exists = Path::new(&clean).exists();
            candidates.push(ResolvedSavePathCandidate {
                path: clean,
                source: source.to_string(),
                exists,
                note,
            });
        }
    };

    if let Some(ref configured) = game.save_game_dir {
        if !configured.trim().is_empty() {
            push_candidate(
                configured.clone(),
                "configured",
                "Currently saved in LIQUORA".to_string(),
            );
        }
    }

    for (path, note) in collect_local_heuristic_paths(
        &game.title,
        game.developer.as_deref(),
        game.platform_app_id.as_deref(),
        &env,
    ) {
        push_candidate(path, "local_heuristic", note);
    }

    if include_pcgamingwiki {
        if let Ok(wikitext) = fetch_pcgw_wikitext(&game.title).await {
            for raw_path in parse_pcgw_save_templates(&wikitext, &env) {
                push_candidate(
                    raw_path,
                    "pcgamingwiki",
                    "Resolved from PCGamingWiki save location table".to_string(),
                );
            }
        }
    }

    // Existing directories first, configured always top
    candidates.sort_by(|a, b| {
        let a_rank = if a.source == "configured" {
            0
        } else if a.exists {
            1
        } else {
            2
        };
        let b_rank = if b.source == "configured" {
            0
        } else if b.exists {
            1
        } else {
            2
        };
        a_rank.cmp(&b_rank).then_with(|| a.path.cmp(&b.path))
    });

    Ok(candidates)
}

pub fn collect_local_heuristic_paths(
    title: &str,
    developer: Option<&str>,
    platform_app_id: Option<&str>,
    env: &EnvPathMap,
) -> Vec<(String, String)> {
    let mut results = Vec::new();
    let title_clean = sanitize_folder_name(title);
    let dev_clean = developer
        .map(sanitize_folder_name)
        .filter(|s| !s.is_empty());

    if let Some(ref up) = env.userprofile {
        let p = Path::new(up).join("Saved Games").join(&title_clean);
        if p.exists() {
            results.push((
                p.to_string_lossy().to_string(),
                "Detected in Windows Saved Games".to_string(),
            ));
        }
    }

    if let Some(ref docs) = env.documents {
        let my_games = Path::new(docs).join("My Games").join(&title_clean);
        if my_games.exists() {
            results.push((
                my_games.to_string_lossy().to_string(),
                "Detected in Documents/My Games".to_string(),
            ));
        }
    }

    if let Some(ref appdata) = env.appdata {
        let p = Path::new(appdata).join(&title_clean);
        if p.exists() {
            results.push((
                p.to_string_lossy().to_string(),
                "Detected in AppData/Roaming".to_string(),
            ));
        }
        if let Some(ref dev) = dev_clean {
            let dp = Path::new(appdata).join(dev).join(&title_clean);
            if dp.exists() {
                results.push((
                    dp.to_string_lossy().to_string(),
                    "Detected in AppData/Roaming (Developer folder)".to_string(),
                ));
            }
        }
    }

    if let Some(ref local) = env.localappdata {
        let p = Path::new(local).join(&title_clean);
        if p.exists() {
            results.push((
                p.to_string_lossy().to_string(),
                "Detected in AppData/Local".to_string(),
            ));
        }
        if let Some(local_low) = Path::new(local).parent().map(|p| p.join("LocalLow")) {
            if let Some(ref dev) = dev_clean {
                let ll = local_low.join(dev).join(&title_clean);
                if ll.exists() {
                    results.push((
                        ll.to_string_lossy().to_string(),
                        "Detected in AppData/LocalLow (Unity/Developer folder)".to_string(),
                    ));
                }
            }
        }
    }

    if let Some(ref install) = env.install_dir {
        for sub in ["Saves", "saves", "SaveData", "savedata", "Save"] {
            let p = Path::new(install).join(sub);
            if p.exists() && p.is_dir() {
                results.push((
                    p.to_string_lossy().to_string(),
                    format!("Detected inside install directory ({sub})"),
                ));
            }
        }
    }

    // Check Steam userdata/<uid>/<appid>/remote when Steam AppID is numeric
    if let Some(app_id) = platform_app_id.filter(|id| id.chars().all(|c| c.is_ascii_digit())) {
        for steam_base in [
            PathBuf::from(r"C:\Program Files (x86)\Steam\userdata"),
            PathBuf::from(r"C:\Program Files\Steam\userdata"),
        ] {
            if let Ok(entries) = std::fs::read_dir(&steam_base) {
                for entry in entries.flatten() {
                    let remote = entry.path().join(app_id).join("remote");
                    if remote.exists() && remote.is_dir() {
                        results.push((
                            remote.to_string_lossy().to_string(),
                            "Detected in Steam userdata remote cloud folder".to_string(),
                        ));
                    }
                }
            }
        }
    }

    results
}

async fn fetch_pcgw_wikitext(title: &str) -> Result<String, ()> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(10))
        .user_agent("LIQUORA-Desktop/0.1")
        .build()
        .map_err(|_| ())?;

    let page = title.trim().replace(' ', "_");
    let resp = client
        .get("https://www.pcgamingwiki.com/w/api.php")
        .query(&[
            ("action", "parse"),
            ("page", page.as_str()),
            ("prop", "wikitext"),
            ("redirects", "1"),
            ("format", "json"),
        ])
        .send()
        .await
        .map_err(|_| ())?;

    if !resp.status().is_success() {
        return Err(());
    }

    let env: PcgwParseEnvelope = resp.json().await.map_err(|_| ())?;
    let text = env
        .parse
        .and_then(|p| p.wikitext)
        .and_then(|v| {
            v.get("*")
                .and_then(|x| x.as_str())
                .map(ToOwned::to_owned)
                .or_else(|| v.as_str().map(ToOwned::to_owned))
        })
        .ok_or(())?;

    Ok(text)
}

pub fn parse_pcgw_save_templates(wikitext: &str, env: &EnvPathMap) -> Vec<String> {
    let mut paths = Vec::new();
    let lower = wikitext.to_lowercase();
    let marker = "{{game data/saves|";
    let mut cursor = 0usize;

    while let Some(rel_idx) = lower[cursor..].find(marker) {
        let start = cursor + rel_idx + marker.len();
        let Some(end_rel) = find_template_close(&wikitext[start..]) else {
            break;
        };
        let body = &wikitext[start..start + end_rel];
        cursor = start + end_rel + 2;

        // Split top-level pipe arguments (ignoring nested {{p|...}})
        let parts = split_top_level_pipes(body);
        if parts.len() < 2 {
            continue;
        }
        let os_label = parts[0].trim().to_lowercase();
        if !os_label.contains("windows")
            && !os_label.contains("steam")
            && !os_label.contains("epic")
        {
            continue;
        }

        for raw_arg in &parts[1..] {
            let trimmed = raw_arg.trim();
            if trimmed.is_empty() || trimmed.contains('=') {
                continue;
            }
            if let Some(expanded) = expand_pcgw_tokens(trimmed, env) {
                paths.push(expanded);
            }
        }
    }

    paths
}

fn find_template_close(slice: &str) -> Option<usize> {
    let bytes = slice.as_bytes();
    let mut depth = 1i32;
    let mut i = 0usize;
    while i + 1 < bytes.len() {
        if bytes[i] == b'{' && bytes[i + 1] == b'{' {
            depth += 1;
            i += 2;
        } else if bytes[i] == b'}' && bytes[i + 1] == b'}' {
            depth -= 1;
            if depth == 0 {
                return Some(i);
            }
            i += 2;
        } else {
            i += 1;
        }
    }
    None
}

fn split_top_level_pipes(body: &str) -> Vec<&str> {
    let bytes = body.as_bytes();
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut last = 0usize;
    let mut i = 0usize;
    while i < bytes.len() {
        if i + 1 < bytes.len() && bytes[i] == b'{' && bytes[i + 1] == b'{' {
            depth += 1;
            i += 2;
        } else if i + 1 < bytes.len() && bytes[i] == b'}' && bytes[i + 1] == b'}' {
            depth = (depth - 1).max(0);
            i += 2;
        } else if bytes[i] == b'|' && depth == 0 {
            out.push(&body[last..i]);
            last = i + 1;
            i += 1;
        } else {
            i += 1;
        }
    }
    out.push(&body[last..]);
    out
}

fn parent_dir_str(path: &str) -> Option<&str> {
    let trimmed = path.trim_end_matches(['\\', '/']);
    let idx = trimmed.rfind(['\\', '/'])?;
    Some(&trimmed[..idx])
}

fn expand_pcgw_tokens(raw: &str, env: &EnvPathMap) -> Option<String> {
    let mut out = raw.replace("{{P|", "{{p|");
    if let Some(ref appdata) = env.appdata {
        out = out.replace("{{p|appdata}}", appdata);
    }
    if let Some(ref local) = env.localappdata {
        out = out.replace("{{p|localappdata}}", local);
        if let Some(parent) = parent_dir_str(local) {
            let ll = format!("{parent}\\LocalLow");
            out = out.replace("{{p|userprofile}}\\AppData\\LocalLow", &ll);
        }
    }
    if let Some(ref up) = env.userprofile {
        out = out.replace("{{p|userprofile}}", up);
        out = out.replace(
            "{{p|savedgames}}",
            &format!("{}\\Saved Games", up.trim_end_matches(['\\', '/'])),
        );
    }
    if let Some(ref docs) = env.documents {
        out = out.replace("{{p|mydocuments}}", docs);
        out = out.replace(
            "{{p|mygames}}",
            &format!("{}\\My Games", docs.trim_end_matches(['\\', '/'])),
        );
    }
    if let Some(ref install) = env.install_dir {
        out = out.replace("{{p|game}}", install);
    }

    // Strip any trailing file wildcard or unexpanded template markers
    if out.contains("{{") {
        return None;
    }
    let normalized = out.replace('/', "\\");
    Some(normalized)
}

fn sanitize_folder_name(raw: &str) -> String {
    raw.chars()
        .filter(|c| !matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*'))
        .collect::<String>()
        .trim()
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_expands_pcgamingwiki_save_path_templates() {
        let env = EnvPathMap {
            userprofile: Some(r"C:\Users\Player".to_string()),
            appdata: Some(r"C:\Users\Player\AppData\Roaming".to_string()),
            localappdata: Some(r"C:\Users\Player\AppData\Local".to_string()),
            documents: Some(r"C:\Users\Player\Documents".to_string()),
            install_dir: Some(r"D:\Games\Hollow Knight".to_string()),
        };

        let wiki = r#"
==Game data==
{{Game data/saves|Windows|{{p|userprofile}}\AppData\LocalLow\Team Cherry\Hollow Knight}}
{{Game data/saves|Windows|{{p|mygames}}\Skyrim Special Edition\Saves}}
{{Game data/saves|Linux|{{p|xdgdatahome}}/HollowKnight}}
"#;

        let resolved = parse_pcgw_save_templates(wiki, &env);
        assert_eq!(resolved.len(), 2);
        assert_eq!(
            resolved[0],
            r"C:\Users\Player\AppData\LocalLow\Team Cherry\Hollow Knight"
        );
        assert_eq!(
            resolved[1],
            r"C:\Users\Player\Documents\My Games\Skyrim Special Edition\Saves"
        );
    }
}
