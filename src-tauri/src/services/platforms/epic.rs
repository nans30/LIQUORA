use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine;
use serde::Deserialize;

use crate::services::platforms::steam::RawPlatformGame;
use crate::services::scanner::{calculate_dir_size_bytes, pick_best_executable_in_folder};

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct EpicItemManifest {
    app_name: Option<String>,
    display_name: Option<String>,
    install_location: Option<String>,
    launch_executable: Option<String>,
    install_size: Option<i64>,
    app_version_string: Option<String>,
    main_game_app_name: Option<String>,
    #[serde(rename = "bIsIncompleteInstall")]
    is_incomplete: Option<bool>,
    app_categories: Option<Vec<String>>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct LauncherInstalledFile {
    installation_list: Vec<LauncherInstalledEntry>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct LauncherInstalledEntry {
    app_name: String,
    install_location: String,
    app_version: Option<String>,
}

pub fn detect_epic_games() -> (bool, Vec<RawPlatformGame>, Option<String>) {
    let manifest_dir = locate_epic_manifests_dir();
    let installed_dat = locate_epic_installed_dat();

    if manifest_dir.is_none() && installed_dat.is_none() {
        return (
            false,
            Vec::new(),
            Some("Epic Games Launcher manifests not detected on this system".to_string()),
        );
    }

    let mut games = Vec::new();
    let mut seen_apps = HashSet::new();

    if let Some(dir) = manifest_dir {
        if let Ok(entries) = fs::read_dir(&dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().and_then(|e| e.to_str()) != Some("item") {
                    continue;
                }
                let Ok(raw) = fs::read_to_string(&path) else {
                    continue;
                };
                if let Some(game) = parse_epic_item_manifest(&raw) {
                    if seen_apps.insert(game.platform_app_id.clone()) {
                        games.push(game);
                    }
                }
            }
        }
    }

    if let Some(dat_path) = installed_dat {
        if let Ok(raw) = fs::read_to_string(&dat_path) {
            for game in parse_launcher_installed_dat(&raw) {
                if seen_apps.insert(game.platform_app_id.clone()) {
                    games.push(game);
                }
            }
        }
    }

    (true, games, None)
}

pub fn parse_epic_item_manifest(raw: &str) -> Option<RawPlatformGame> {
    let manifest: EpicItemManifest = serde_json::from_str(raw).ok()?;
    if manifest.is_incomplete.unwrap_or(false) {
        return None;
    }

    let app_name = manifest.app_name?.trim().to_string();
    if app_name.is_empty() || app_name.starts_with("UE_") {
        return None;
    }

    // Filter out DLCs whose MainGameAppName differs from AppName
    if let Some(ref main_app) = manifest.main_game_app_name {
        if !main_app.is_empty() && *main_app != app_name {
            return None;
        }
    }

    // Skip engine / plugin categories if explicitly tagged without "games"
    if let Some(ref cats) = manifest.app_categories {
        let has_engine_only = cats.iter().any(|c| c.eq_ignore_ascii_case("engines"))
            && !cats.iter().any(|c| c.eq_ignore_ascii_case("games"));
        if has_engine_only {
            return None;
        }
    }

    let display_name = manifest
        .display_name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(&app_name)
        .to_string();
    let install_dir = manifest.install_location?.trim().to_string();
    if install_dir.is_empty() {
        return None;
    }

    let install_path = Path::new(&install_dir);
    let executable_path = manifest
        .launch_executable
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|rel| install_path.join(rel).display().to_string())
        .or_else(|| {
            if install_path.is_dir() {
                pick_best_executable_in_folder(install_path, 3).map(|p| p.display().to_string())
            } else {
                None
            }
        });

    let size_bytes = manifest.install_size.unwrap_or(0).max(0);
    let final_size = if size_bytes > 0 {
        size_bytes
    } else if install_path.is_dir() {
        calculate_dir_size_bytes(install_path)
    } else {
        0
    };

    Some(RawPlatformGame {
        title: display_name,
        platform: "epic".to_string(),
        launch_uri: Some(format!(
            "com.epicgames.launcher://apps/{app_name}?action=launch&silent=true"
        )),
        platform_app_id: app_name,
        install_dir,
        executable_path,
        size_bytes: final_size,
        game_version: manifest.app_version_string,
    })
}

pub fn parse_launcher_installed_dat(raw: &str) -> Vec<RawPlatformGame> {
    let Ok(parsed) = serde_json::from_str::<LauncherInstalledFile>(raw) else {
        return Vec::new();
    };
    let mut games = Vec::new();
    for entry in parsed.installation_list {
        if entry.app_name.starts_with("UE_") {
            continue;
        }
        let install_path = Path::new(&entry.install_location);
        let title = install_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or(&entry.app_name)
            .to_string();
        let exe = if install_path.is_dir() {
            pick_best_executable_in_folder(install_path, 3).map(|p| p.display().to_string())
        } else {
            None
        };
        games.push(RawPlatformGame {
            title,
            platform: "epic".to_string(),
            launch_uri: Some(format!(
                "com.epicgames.launcher://apps/{}?action=launch&silent=true",
                entry.app_name
            )),
            platform_app_id: entry.app_name,
            install_dir: entry.install_location,
            executable_path: exe,
            size_bytes: 0,
            game_version: entry.app_version,
        });
    }
    games
}

fn locate_epic_manifests_dir() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        let program_data =
            std::env::var("PROGRAMDATA").unwrap_or_else(|_| "C:\\ProgramData".to_string());
        let p = PathBuf::from(program_data)
            .join("Epic")
            .join("EpicGamesLauncher")
            .join("Data")
            .join("Manifests");
        p.is_dir().then_some(p)
    }

    #[cfg(not(target_os = "windows"))]
    {
        None
    }
}

fn locate_epic_installed_dat() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        let program_data =
            std::env::var("PROGRAMDATA").unwrap_or_else(|_| "C:\\ProgramData".to_string());
        let p = PathBuf::from(program_data)
            .join("Epic")
            .join("UnrealEngineLauncher")
            .join("LauncherInstalled.dat");
        p.is_file().then_some(p)
    }

    #[cfg(not(target_os = "windows"))]
    {
        None
    }
}

fn locate_epic_catcache_bin() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        let program_data =
            std::env::var("PROGRAMDATA").unwrap_or_else(|_| "C:\\ProgramData".to_string());
        let p = PathBuf::from(program_data)
            .join("Epic")
            .join("EpicGamesLauncher")
            .join("Data")
            .join("Catalog")
            .join("catcache.bin");
        p.is_file().then_some(p)
    }

    #[cfg(not(target_os = "windows"))]
    {
        None
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct EpicCatalogEntry {
    id: Option<String>,
    namespace: Option<String>,
    title: Option<String>,
    description: Option<String>,
    developer: Option<String>,
    categories: Option<Vec<EpicCatalogCategory>>,
    release_info: Option<Vec<EpicReleaseInfo>>,
    main_game_item: Option<serde_json::Value>,
    key_images: Option<Vec<EpicKeyImage>>,
}

#[derive(Debug, Deserialize)]
struct EpicKeyImage {
    #[serde(rename = "type")]
    image_type: Option<String>,
    url: Option<String>,
}

#[derive(Debug, Clone)]
pub struct EpicCatalogArtMeta {
    pub description: Option<String>,
    pub developer: Option<String>,
    pub cover_url: Option<String>,
    pub banner_url: Option<String>,
    pub logo_url: Option<String>,
}

/// Builds a map of Epic `app_id -> (cover_url, banner_url, logo_url, developer, description)`
/// directly from local `catcache.bin` so even Epic-exclusive titles always get official artwork.
pub fn build_epic_catcache_artwork_map() -> std::collections::HashMap<String, EpicCatalogArtMeta> {
    let mut map = std::collections::HashMap::new();
    let Some(cache_path) = locate_epic_catcache_bin() else {
        return map;
    };
    let Ok(raw_bytes) = fs::read(&cache_path) else {
        return map;
    };
    let raw_str = String::from_utf8_lossy(&raw_bytes);
    let cleaned: String = raw_str.chars().filter(|c| !c.is_whitespace()).collect();
    let decoded = match BASE64.decode(cleaned.as_bytes()) {
        Ok(bytes) => bytes,
        Err(_) => raw_bytes,
    };
    let json_text = String::from_utf8_lossy(&decoded);
    let Ok(entries) = serde_json::from_str::<Vec<EpicCatalogEntry>>(&json_text) else {
        return map;
    };

    for entry in entries {
        let app_id = entry
            .release_info
            .as_ref()
            .and_then(|list| {
                list.iter()
                    .find_map(|r| r.app_id.as_deref().map(str::trim).filter(|s| !s.is_empty()))
            })
            .or_else(|| entry.id.as_deref().map(str::trim).filter(|s| !s.is_empty()))
            .unwrap_or("")
            .to_string();
        if app_id.is_empty() {
            continue;
        }
        let images = entry.key_images.unwrap_or_default();
        let pick_img = |types: &[&str]| -> Option<String> {
            for &t in types {
                if let Some(u) = images.iter().find_map(|img| {
                    let matched = img
                        .image_type
                        .as_deref()
                        .is_some_and(|it| it.eq_ignore_ascii_case(t));
                    if matched {
                        img.url
                            .as_deref()
                            .map(str::trim)
                            .filter(|s| !s.is_empty())
                            .map(ToOwned::to_owned)
                    } else {
                        None
                    }
                }) {
                    return Some(u);
                }
            }
            None
        };

        let cover_url = pick_img(&[
            "DieselGameBoxTall",
            "OfferImageTall",
            "Thumbnail",
            "DieselGameBox",
        ]);
        let banner_url = pick_img(&[
            "DieselGameBox",
            "OfferImageWide",
            "DieselStoreFrontWide",
            "Featured",
        ]);
        let logo_url = pick_img(&["DieselGameBoxLogo", "ProductLogo"]);

        map.insert(
            app_id,
            EpicCatalogArtMeta {
                description: entry
                    .description
                    .as_deref()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(ToOwned::to_owned),
                developer: entry
                    .developer
                    .as_deref()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(ToOwned::to_owned),
                cover_url,
                banner_url,
                logo_url,
            },
        );
    }

    map
}

#[derive(Debug, Deserialize)]
struct EpicCatalogCategory {
    path: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct EpicReleaseInfo {
    app_id: Option<String>,
}

pub fn detect_epic_owned_uninstalled_games(
    installed_app_ids: &HashSet<String>,
) -> (bool, Vec<RawPlatformGame>, Option<String>) {
    let Some(cache_path) = locate_epic_catcache_bin() else {
        return (
            false,
            Vec::new(),
            Some("Epic Games catalog cache (catcache.bin) not found. Sign in to Epic Games Launcher once to populate it.".to_string()),
        );
    };

    let Ok(raw_bytes) = fs::read(&cache_path) else {
        return (
            true,
            Vec::new(),
            Some("Unable to read Epic Games catcache.bin".to_string()),
        );
    };

    let raw_str = String::from_utf8_lossy(&raw_bytes);
    let cleaned: String = raw_str.chars().filter(|c| !c.is_whitespace()).collect();
    let decoded = match BASE64.decode(cleaned.as_bytes()) {
        Ok(bytes) => bytes,
        Err(_) => raw_bytes,
    };

    let json_text = String::from_utf8_lossy(&decoded);
    let games = parse_epic_catcache_json(&json_text, installed_app_ids);
    let note = if games.is_empty() {
        Some("All owned Epic Games titles are already installed or imported".to_string())
    } else {
        None
    };
    (true, games, note)
}

pub fn parse_epic_catcache_json(
    raw_json: &str,
    installed_app_ids: &HashSet<String>,
) -> Vec<RawPlatformGame> {
    let Ok(entries) = serde_json::from_str::<Vec<EpicCatalogEntry>>(raw_json) else {
        return Vec::new();
    };

    let mut games = Vec::new();
    let mut seen = HashSet::new();

    for entry in entries {
        // Skip DLC / add-ons that point to a parent game (Epic sets {"namespace":"","id":""} on base games)
        let has_parent_game = entry
            .main_game_item
            .as_ref()
            .and_then(|v| v.get("id"))
            .and_then(|v| v.as_str())
            .is_some_and(|s| !s.trim().is_empty());
        if has_parent_game {
            continue;
        }
        let cats = entry.categories.unwrap_or_default();
        let is_excluded = cats.iter().any(|c| {
            let p = c.path.to_lowercase();
            p.contains("addons")
                || p.contains("engines")
                || p.contains("plugins")
                || p.contains("dlc")
                || p.contains("soundtrack")
                || p.contains("digitalextras")
                || p.contains("editor")
                || p.contains("testing")
        });
        if is_excluded {
            continue;
        }
        let is_game_cat = cats
            .iter()
            .any(|c| c.path.to_lowercase().starts_with("games"));
        if !is_game_cat {
            continue;
        }

        let title = entry
            .title
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or("")
            .to_string();
        if title.is_empty() {
            continue;
        }

        let app_id = entry
            .release_info
            .as_ref()
            .and_then(|list| {
                list.iter()
                    .find_map(|r| r.app_id.as_deref().map(str::trim).filter(|s| !s.is_empty()))
            })
            .or_else(|| entry.id.as_deref().map(str::trim).filter(|s| !s.is_empty()))
            .unwrap_or("")
            .to_string();

        if app_id.is_empty()
            || app_id.starts_with("UE_")
            || installed_app_ids.contains(&app_id)
            || !seen.insert(app_id.clone())
        {
            continue;
        }

        let launch_uri = if let (Some(ns), Some(item_id)) = (
            entry.namespace.as_deref().filter(|s| !s.trim().is_empty()),
            entry.id.as_deref().filter(|s| !s.trim().is_empty()),
        ) {
            format!(
                "com.epicgames.launcher://apps/{ns}%3A{item_id}%3A{app_id}?action=launch&silent=true"
            )
        } else {
            format!("com.epicgames.launcher://apps/{app_id}?action=launch&silent=true")
        };

        games.push(RawPlatformGame {
            title,
            platform: "epic".to_string(),
            platform_app_id: app_id,
            install_dir: String::new(),
            executable_path: None,
            launch_uri: Some(launch_uri),
            size_bytes: 0,
            game_version: None,
        });
    }

    games
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_epic_item_manifest_and_filters_engine_and_dlcs() {
        let game_json = r#"{
            "AppName": "Min",
            "DisplayName": "Hades",
            "InstallLocation": "D:\\EpicGames\\Hades",
            "LaunchExecutable": "x64\\Hades.exe",
            "InstallSize": 11500000000,
            "AppVersionString": "1.38290",
            "MainGameAppName": "Min",
            "bIsIncompleteInstall": false,
            "AppCategories": ["games", "public"]
        }"#;

        let parsed = parse_epic_item_manifest(game_json).expect("parse epic game");
        assert_eq!(parsed.title, "Hades");
        assert_eq!(parsed.platform_app_id, "Min");
        assert_eq!(
            parsed.launch_uri.as_deref(),
            Some("com.epicgames.launcher://apps/Min?action=launch&silent=true")
        );
        assert!(parsed
            .executable_path
            .as_deref()
            .unwrap_or_default()
            .ends_with("Hades.exe"));

        let dlc_json = r#"{
            "AppName": "Min_Soundtrack",
            "DisplayName": "Hades Soundtrack",
            "InstallLocation": "D:\\EpicGames\\Hades",
            "MainGameAppName": "Min",
            "bIsIncompleteInstall": false
        }"#;
        assert!(parse_epic_item_manifest(dlc_json).is_none());

        let ue_json = r#"{
            "AppName": "UE_5.4",
            "DisplayName": "Unreal Engine 5.4",
            "InstallLocation": "D:\\UE_5.4",
            "AppCategories": ["engines"]
        }"#;
        assert!(parse_epic_item_manifest(ue_json).is_none());
    }

    #[test]
    fn parses_epic_catcache_owned_uninstalled_games_and_filters_dlcs() {
        let catcache_json = r#"[
            {
                "id": "item-1",
                "namespace": "ns-control",
                "title": "Control",
                "categories": [{"path": "games"}, {"path": "public"}],
                "mainGameItem": {"namespace": "", "id": ""},
                "releaseInfo": [{"appId": "Calluna"}]
            },
            {
                "id": "item-2",
                "namespace": "ns-hades",
                "title": "Hades",
                "categories": [{"path": "games"}],
                "releaseInfo": [{"appId": "Min"}]
            },
            {
                "id": "item-3",
                "namespace": "ns-control",
                "title": "Control Season Pass",
                "categories": [{"path": "games"}, {"path": "addons"}],
                "mainGameItem": {"id": "item-1"},
                "releaseInfo": [{"appId": "CallunaDLC"}]
            }
        ]"#;

        let mut installed = HashSet::new();
        installed.insert("Min".to_string());

        let owned = parse_epic_catcache_json(catcache_json, &installed);
        assert_eq!(owned.len(), 1);
        assert_eq!(owned[0].title, "Control");
        assert_eq!(owned[0].platform_app_id, "Calluna");
        assert!(owned[0]
            .launch_uri
            .as_deref()
            .unwrap_or_default()
            .contains("ns-control%3Aitem-1%3ACalluna"));
    }
}
