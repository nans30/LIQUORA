use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use crate::services::scanner::{calculate_dir_size_bytes, pick_best_executable_in_folder};

const IGNORED_STEAM_APP_IDS: &[&str] = &["228980", "250820", "1070560", "1391110", "1628350"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawPlatformGame {
    pub title: String,
    pub platform: String,
    pub platform_app_id: String,
    pub install_dir: String,
    pub executable_path: Option<String>,
    pub launch_uri: Option<String>,
    pub size_bytes: i64,
    pub game_version: Option<String>,
}

#[derive(Debug, Clone)]
pub struct SteamManifest {
    pub app_id: String,
    pub name: String,
    pub install_dir: String,
    pub size_on_disk: i64,
    pub state_flags: Option<u32>,
}

pub fn detect_steam_games() -> (bool, Vec<RawPlatformGame>, Option<String>) {
    let Some(steam_root) = locate_steam_root() else {
        return (
            false,
            Vec::new(),
            Some("Steam installation not detected on this system".to_string()),
        );
    };

    let library_roots = collect_steam_library_roots(&steam_root);
    let mut games = Vec::new();
    let mut seen_ids = HashSet::new();

    for lib_root in library_roots {
        let steamapps = lib_root.join("steamapps");
        let Ok(entries) = fs::read_dir(&steamapps) else {
            continue;
        };

        for entry in entries.flatten() {
            let path = entry.path();
            let Some(file_name) = path.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            if !file_name.starts_with("appmanifest_") || !file_name.ends_with(".acf") {
                continue;
            }
            let Ok(content) = fs::read_to_string(&path) else {
                continue;
            };
            let Some(manifest) = parse_app_manifest_acf(&content) else {
                continue;
            };

            if !is_playable_steam_manifest(&manifest) || !seen_ids.insert(manifest.app_id.clone()) {
                continue;
            }

            let full_install_dir = steamapps.join("common").join(&manifest.install_dir);
            let exe_path = if full_install_dir.is_dir() {
                pick_best_executable_in_folder(&full_install_dir, 3)
                    .map(|p| p.display().to_string())
            } else {
                None
            };
            let size_bytes = if manifest.size_on_disk > 0 {
                manifest.size_on_disk
            } else if full_install_dir.is_dir() {
                calculate_dir_size_bytes(&full_install_dir)
            } else {
                0
            };

            games.push(RawPlatformGame {
                title: manifest.name,
                platform: "steam".to_string(),
                launch_uri: Some(format!("steam://rungameid/{}", manifest.app_id)),
                platform_app_id: manifest.app_id,
                install_dir: full_install_dir.display().to_string(),
                executable_path: exe_path,
                size_bytes,
                game_version: None,
            });
        }
    }

    (true, games, None)
}

pub fn collect_steam_library_roots(steam_root: &Path) -> Vec<PathBuf> {
    let mut roots = Vec::new();
    let mut seen = HashSet::new();

    let primary_norm = steam_root.display().to_string().to_lowercase();
    if seen.insert(primary_norm) {
        roots.push(steam_root.to_path_buf());
    }

    let vdf_path = steam_root.join("steamapps").join("libraryfolders.vdf");
    if let Ok(raw) = fs::read_to_string(&vdf_path) {
        for extra in parse_library_folders_vdf(&raw) {
            let norm = extra.display().to_string().to_lowercase();
            if extra.is_dir() && seen.insert(norm) {
                roots.push(extra);
            }
        }
    }

    roots
}

pub fn parse_library_folders_vdf(content: &str) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    for line in content.lines() {
        let tokens = extract_quoted_tokens(line);
        if tokens.len() >= 2 {
            let key = tokens[0].to_lowercase();
            let val = unescape_vdf_string(&tokens[1]);
            let is_path_key = key == "path" && !val.is_empty();
            let is_legacy_numeric_path = key.chars().all(|c| c.is_ascii_digit())
                && (val.contains('\\') || val.contains('/'));
            if is_path_key || is_legacy_numeric_path {
                paths.push(PathBuf::from(val));
            }
        }
    }
    paths
}

pub fn parse_app_manifest_acf(content: &str) -> Option<SteamManifest> {
    let mut app_id = None;
    let mut name = None;
    let mut install_dir = None;
    let mut size_on_disk: i64 = 0;
    let mut state_flags = None;

    for line in content.lines() {
        let tokens = extract_quoted_tokens(line);
        if tokens.len() >= 2 {
            let key = tokens[0].to_lowercase();
            let val = unescape_vdf_string(&tokens[1]);
            match key.as_str() {
                "appid" => app_id = Some(val),
                "name" => name = Some(val),
                "installdir" => install_dir = Some(val),
                "sizeondisk" => size_on_disk = val.parse::<i64>().unwrap_or(0),
                "stateflags" => state_flags = val.parse::<u32>().ok(),
                _ => {}
            }
        }
    }

    Some(SteamManifest {
        app_id: app_id?,
        name: name?,
        install_dir: install_dir?,
        size_on_disk,
        state_flags,
    })
}

fn is_playable_steam_manifest(m: &SteamManifest) -> bool {
    if IGNORED_STEAM_APP_IDS.contains(&m.app_id.as_str()) {
        return false;
    }
    let lower = m.name.to_lowercase();
    if lower.starts_with("proton ")
        || lower.starts_with("steam linux runtime")
        || lower.contains("steamworks common redistributables")
    {
        return false;
    }
    // StateFlags bit 4 = Fully Installed; allow if absent or set
    if let Some(flags) = m.state_flags {
        if flags > 0 && (flags & 4) == 0 {
            return false;
        }
    }
    true
}

fn extract_quoted_tokens(line: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut chars = line.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '"' {
            let mut buf = String::new();
            while let Some(inner) = chars.next() {
                if inner == '\\' {
                    buf.push('\\');
                    if let Some(escaped) = chars.next() {
                        buf.push(escaped);
                    }
                } else if inner == '"' {
                    break;
                } else {
                    buf.push(inner);
                }
            }
            tokens.push(buf);
        }
    }
    tokens
}

fn unescape_vdf_string(raw: &str) -> String {
    raw.replace("\\\\", "\\").replace("\\\"", "\"")
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalSteamAccount {
    pub steam_id: String,
    pub persona_name: String,
    pub most_recent: bool,
}

pub fn detect_local_steam_account() -> Option<LocalSteamAccount> {
    let accounts = detect_all_local_steam_accounts();
    accounts
        .iter()
        .find(|a| a.most_recent)
        .cloned()
        .or_else(|| accounts.into_iter().next())
}

pub fn detect_all_local_steam_accounts() -> Vec<LocalSteamAccount> {
    let Some(steam_root) = locate_steam_root() else {
        return Vec::new();
    };
    let loginusers_path = steam_root.join("config").join("loginusers.vdf");
    let Ok(raw) = fs::read_to_string(loginusers_path) else {
        return Vec::new();
    };
    parse_all_loginusers_vdf(&raw)
}

pub fn parse_loginusers_vdf(content: &str) -> Option<LocalSteamAccount> {
    let accounts = parse_all_loginusers_vdf(content);
    accounts
        .iter()
        .find(|a| a.most_recent)
        .cloned()
        .or_else(|| accounts.into_iter().next())
}

pub fn parse_all_loginusers_vdf(content: &str) -> Vec<LocalSteamAccount> {
    let mut accounts: Vec<LocalSteamAccount> = Vec::new();
    let mut current_id: Option<String> = None;
    let mut current_persona = String::new();
    let mut current_account_name = String::new();
    let mut current_most_recent = false;
    let mut depth: i32 = 0;

    for raw_line in content.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with("//") {
            continue;
        }
        if line == "{" {
            depth += 1;
            continue;
        }
        if line == "}" {
            if depth == 2 {
                if let Some(id) = current_id.take() {
                    let display = if !current_persona.is_empty() {
                        current_persona.clone()
                    } else if !current_account_name.is_empty() {
                        current_account_name.clone()
                    } else {
                        id.clone()
                    };
                    accounts.push(LocalSteamAccount {
                        steam_id: id,
                        persona_name: display,
                        most_recent: current_most_recent,
                    });
                }
                current_persona.clear();
                current_account_name.clear();
                current_most_recent = false;
            }
            depth = (depth - 1).max(0);
            continue;
        }

        let tokens = extract_quoted_tokens(line);
        if depth == 1 && tokens.len() == 1 {
            let candidate = tokens[0].trim();
            if candidate.len() >= 16 && candidate.chars().all(|c| c.is_ascii_digit()) {
                current_id = Some(candidate.to_string());
                current_persona.clear();
                current_account_name.clear();
                current_most_recent = false;
            }
        } else if depth == 2 && tokens.len() >= 2 && current_id.is_some() {
            let key = tokens[0].to_lowercase();
            let val = unescape_vdf_string(&tokens[1]);
            match key.as_str() {
                "personaname" => current_persona = val,
                "accountname" => current_account_name = val,
                "mostrecent" => current_most_recent = val == "1",
                _ => {}
            }
        }
    }

    accounts
}

/// Maps every Steam AppID found across all local Steam `userdata/<account32>/config/localconfig.vdf`
/// files to `(max_playtime_minutes, comma_separated_owner_names)`.
pub fn build_steam_app_account_owners() -> std::collections::HashMap<String, (i64, String)> {
    let Some(steam_root) = locate_steam_root() else {
        return std::collections::HashMap::new();
    };
    let userdata = steam_root.join("userdata");
    let Ok(entries) = fs::read_dir(&userdata) else {
        return std::collections::HashMap::new();
    };

    let accounts = detect_all_local_steam_accounts();
    let mut name_by_acc32: std::collections::HashMap<String, String> =
        std::collections::HashMap::new();
    for acc in accounts {
        if let Ok(id64) = acc.steam_id.parse::<u64>() {
            if let Some(id32) = id64.checked_sub(76_561_197_960_265_728) {
                name_by_acc32.insert(id32.to_string(), acc.persona_name);
            }
        }
    }

    let mut per_app: std::collections::HashMap<u64, (i64, Vec<String>)> =
        std::collections::HashMap::new();

    for entry in entries.flatten() {
        let folder_name = entry.file_name().to_string_lossy().to_string();
        if !folder_name.chars().all(|c| c.is_ascii_digit()) {
            continue;
        }
        // Only include active Steam accounts present in loginusers.vdf (ignore deleted/orphaned folders)
        let Some(owner_label) = name_by_acc32.get(&folder_name).cloned() else {
            continue;
        };

        let cfg = entry.path().join("config").join("localconfig.vdf");
        let Ok(raw) = fs::read_to_string(&cfg) else {
            continue;
        };
        for (appid, mins) in parse_localconfig_apps_vdf(&raw) {
            let slot = per_app.entry(appid).or_insert_with(|| (0, Vec::new()));
            if mins > slot.0 {
                slot.0 = mins;
            }
            if !slot.1.contains(&owner_label) {
                slot.1.push(owner_label.clone());
            }
        }
    }

    per_app
        .into_iter()
        .map(|(appid, (mins, owners))| (appid.to_string(), (mins, owners.join(", "))))
        .collect()
}

pub fn detect_local_steam_apps_from_userdata(steam_id64: Option<&str>) -> Vec<(u64, i64)> {
    let Some(steam_root) = locate_steam_root() else {
        return Vec::new();
    };
    let userdata = steam_root.join("userdata");
    let Ok(entries) = fs::read_dir(&userdata) else {
        return Vec::new();
    };

    // Convert 64-bit SteamID to 32-bit account folder name when provided
    let target_account32 = steam_id64
        .and_then(|s| s.trim().parse::<u64>().ok())
        .and_then(|id64| id64.checked_sub(76_561_197_960_265_728))
        .map(|id32| id32.to_string());

    let mut by_app: std::collections::HashMap<u64, i64> = std::collections::HashMap::new();
    for entry in entries.flatten() {
        if let Some(ref target_dir) = target_account32 {
            let folder_name = entry.file_name().to_string_lossy().to_string();
            if folder_name != *target_dir {
                continue;
            }
        }
        let cfg = entry.path().join("config").join("localconfig.vdf");
        let Ok(raw) = fs::read_to_string(&cfg) else {
            continue;
        };
        for (appid, mins) in parse_localconfig_apps_vdf(&raw) {
            let slot = by_app.entry(appid).or_insert(0);
            if mins > *slot {
                *slot = mins;
            }
        }
    }

    let mut out: Vec<(u64, i64)> = by_app.into_iter().collect();
    out.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    out
}

pub fn parse_localconfig_apps_vdf(content: &str) -> Vec<(u64, i64)> {
    let mut results = Vec::new();
    let mut stack: Vec<String> = Vec::new();
    let mut pending_section: Option<String> = None;
    let mut current_appid: Option<u64> = None;
    let mut current_playtime: i64 = 0;
    let mut in_apps_depth: Option<usize> = None;

    for raw_line in content.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with("//") {
            continue;
        }
        if line == "{" {
            let name = pending_section.take().unwrap_or_default();
            stack.push(name.clone());
            if in_apps_depth.is_none() && name.eq_ignore_ascii_case("apps") {
                in_apps_depth = Some(stack.len());
            } else if let Some(apps_d) = in_apps_depth {
                if stack.len() == apps_d + 1 {
                    if let Ok(id) = name.parse::<u64>() {
                        if id > 0 {
                            current_appid = Some(id);
                            current_playtime = 0;
                        }
                    }
                }
            }
            continue;
        }
        if line == "}" {
            if let Some(apps_d) = in_apps_depth {
                if stack.len() == apps_d + 1 {
                    if let Some(id) = current_appid.take() {
                        results.push((id, current_playtime));
                    }
                    current_playtime = 0;
                } else if stack.len() == apps_d {
                    in_apps_depth = None;
                }
            }
            stack.pop();
            continue;
        }

        let tokens = extract_quoted_tokens(line);
        if tokens.len() == 1 {
            pending_section = Some(tokens[0].clone());
        } else if tokens.len() >= 2 {
            pending_section = None;
            if let Some(apps_d) = in_apps_depth {
                if stack.len() == apps_d + 1
                    && current_appid.is_some()
                    && tokens[0].eq_ignore_ascii_case("playtime")
                {
                    if let Ok(mins) = tokens[1].trim().parse::<i64>() {
                        current_playtime = mins.max(0);
                    }
                }
            }
        }
    }

    results
}

fn locate_steam_root() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};
        use winreg::RegKey;

        if let Ok(hkcu) = RegKey::predef(HKEY_CURRENT_USER).open_subkey("Software\\Valve\\Steam") {
            if let Ok(path) = hkcu.get_value::<String, _>("SteamPath") {
                let p = PathBuf::from(path.replace('/', "\\"));
                if p.is_dir() {
                    return Some(p);
                }
            }
        }
        if let Ok(hklm) =
            RegKey::predef(HKEY_LOCAL_MACHINE).open_subkey("SOFTWARE\\WOW6432Node\\Valve\\Steam")
        {
            if let Ok(path) = hklm.get_value::<String, _>("InstallPath") {
                let p = PathBuf::from(path);
                if p.is_dir() {
                    return Some(p);
                }
            }
        }
        for candidate in [
            "C:\\Program Files (x86)\\Steam",
            "C:\\Program Files\\Steam",
            "D:\\Steam",
            "E:\\Steam",
        ] {
            let p = PathBuf::from(candidate);
            if p.join("steamapps").is_dir() {
                return Some(p);
            }
        }
        None
    }

    #[cfg(not(target_os = "windows"))]
    {
        let home = std::env::var("HOME").ok()?;
        for rel in [".local/share/Steam", ".steam/steam", ".steam/root"] {
            let p = PathBuf::from(&home).join(rel);
            if p.join("steamapps").is_dir() {
                return Some(p);
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_localconfig_apps_vdf_with_playtime() {
        let vdf = r#"
        "UserLocalConfigStore"
        {
            "Software"
            {
                "Valve"
                {
                    "Steam"
                    {
                        "apps"
                        {
                            "218620"
                            {
                                "LastPlayed" "1798280000"
                                "Playtime" "420"
                            }
                            "367520"
                            {
                                "LastPlayed" "1798200000"
                            }
                        }
                    }
                }
            }
        }
        "#;
        let apps = parse_localconfig_apps_vdf(vdf);
        assert_eq!(apps.len(), 2);
        assert_eq!(apps[0], (218620, 420));
        assert_eq!(apps[1], (367520, 0));
    }

    #[test]
    fn parses_loginusers_vdf_and_picks_most_recent_steam_account() {
        let vdf = r#"
        "users"
        {
            "76561198000000001"
            {
                "AccountName" "alt_acc"
                "PersonaName" "AltPlayer"
                "MostRecent" "0"
            }
            "76561198012345678"
            {
                "AccountName" "nans30"
                "PersonaName" "Nans"
                "MostRecent" "1"
            }
        }
        "#;
        let acc = parse_loginusers_vdf(vdf).expect("parse loginusers");
        assert_eq!(acc.steam_id, "76561198012345678");
        assert_eq!(acc.persona_name, "Nans");
        assert!(acc.most_recent);
    }

    #[test]
    fn parses_vdf_library_folders_and_acf_manifest() {
        let vdf = r#"
        "libraryfolders"
        {
            "0"
            {
                "path"      "C:\\Program Files (x86)\\Steam"
            }
            "1"
            {
                "path"      "D:\\SteamLibrary"
            }
        }
        "#;
        let libs = parse_library_folders_vdf(vdf);
        assert_eq!(libs.len(), 2);
        assert_eq!(libs[0], PathBuf::from("C:\\Program Files (x86)\\Steam"));
        assert_eq!(libs[1], PathBuf::from("D:\\SteamLibrary"));

        let acf = r#"
        "AppState"
        {
            "appid"         "367520"
            "name"          "Hollow Knight"
            "StateFlags"    "4"
            "installdir"    "Hollow Knight"
            "SizeOnDisk"    "7845234688"
        }
        "#;
        let manifest = parse_app_manifest_acf(acf).expect("parse acf");
        assert_eq!(manifest.app_id, "367520");
        assert_eq!(manifest.name, "Hollow Knight");
        assert_eq!(manifest.size_on_disk, 7_845_234_688);
        assert!(is_playable_steam_manifest(&manifest));

        let redist = SteamManifest {
            app_id: "228980".to_string(),
            name: "Steamworks Common Redistributables".to_string(),
            install_dir: "Steamworks Shared".to_string(),
            size_on_disk: 100,
            state_flags: Some(4),
        };
        assert!(!is_playable_steam_manifest(&redist));
    }
}
