use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use crate::services::platforms::steam::RawPlatformGame;
use crate::services::scanner::{
    calculate_dir_size_bytes, clean_title_from_name, pick_best_executable_in_folder,
};

pub fn detect_gog_games() -> (bool, Vec<RawPlatformGame>, Option<String>) {
    #[cfg(target_os = "windows")]
    {
        use winreg::enums::HKEY_LOCAL_MACHINE;
        use winreg::RegKey;

        let Ok(root) =
            RegKey::predef(HKEY_LOCAL_MACHINE).open_subkey("SOFTWARE\\WOW6432Node\\GOG.com\\Games")
        else {
            return (
                false,
                Vec::new(),
                Some("GOG Galaxy registry entries not found".to_string()),
            );
        };

        let mut games = Vec::new();
        for key_name in root.enum_keys().flatten() {
            let Ok(sub) = root.open_subkey(&key_name) else {
                continue;
            };
            let game_id = sub
                .get_value::<String, _>("gameID")
                .unwrap_or_else(|_| key_name.clone());
            let title = sub
                .get_value::<String, _>("gameName")
                .or_else(|_| sub.get_value::<String, _>("GAMENAME"))
                .unwrap_or_default();
            let install_dir = sub
                .get_value::<String, _>("path")
                .or_else(|_| sub.get_value::<String, _>("PATH"))
                .unwrap_or_default();

            if title.trim().is_empty() || install_dir.trim().is_empty() {
                continue;
            }

            let exe_path = sub
                .get_value::<String, _>("exe")
                .or_else(|_| sub.get_value::<String, _>("EXE"))
                .ok()
                .filter(|s| !s.trim().is_empty())
                .or_else(|| {
                    let p = Path::new(&install_dir);
                    p.is_dir()
                        .then(|| pick_best_executable_in_folder(p, 3))
                        .flatten()
                        .map(|e| e.display().to_string())
                });
            let version = sub.get_value::<String, _>("ver").ok();
            let install_p = Path::new(&install_dir);
            let size_bytes = if install_p.is_dir() {
                calculate_dir_size_bytes(install_p)
            } else {
                0
            };

            games.push(RawPlatformGame {
                title: title.trim().to_string(),
                platform: "gog".to_string(),
                launch_uri: Some(format!("goggalaxy://openGameView/{game_id}")),
                platform_app_id: game_id,
                install_dir: install_dir.trim().to_string(),
                executable_path: exe_path,
                size_bytes,
                game_version: version,
            });
        }

        (true, games, None)
    }

    #[cfg(not(target_os = "windows"))]
    {
        (
            false,
            Vec::new(),
            Some("GOG registry detection is Windows-only".to_string()),
        )
    }
}

pub fn detect_ubisoft_games() -> (bool, Vec<RawPlatformGame>, Option<String>) {
    #[cfg(target_os = "windows")]
    {
        use winreg::enums::HKEY_LOCAL_MACHINE;
        use winreg::RegKey;

        let Ok(root) = RegKey::predef(HKEY_LOCAL_MACHINE)
            .open_subkey("SOFTWARE\\WOW6432Node\\Ubisoft\\Launcher\\Installs")
        else {
            return (
                false,
                Vec::new(),
                Some("Ubisoft Connect installs not detected".to_string()),
            );
        };

        let mut games = Vec::new();
        for install_id in root.enum_keys().flatten() {
            let Ok(sub) = root.open_subkey(&install_id) else {
                continue;
            };
            let Ok(install_dir) = sub.get_value::<String, _>("InstallDir") else {
                continue;
            };
            let trimmed_dir = install_dir.trim().trim_end_matches(['\\', '/']).to_string();
            let path = Path::new(&trimmed_dir);
            if !path.is_dir() {
                continue;
            }
            let raw_name = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or(&install_id);
            let title = clean_title_from_name(raw_name);
            let exe = pick_best_executable_in_folder(path, 3).map(|p| p.display().to_string());
            let size_bytes = calculate_dir_size_bytes(path);

            games.push(RawPlatformGame {
                title: if title.is_empty() {
                    raw_name.to_string()
                } else {
                    title
                },
                platform: "ubisoft".to_string(),
                launch_uri: Some(format!("uplay://launch/{install_id}/0")),
                platform_app_id: install_id,
                install_dir: trimmed_dir,
                executable_path: exe,
                size_bytes,
                game_version: None,
            });
        }

        (true, games, None)
    }

    #[cfg(not(target_os = "windows"))]
    {
        (
            false,
            Vec::new(),
            Some("Ubisoft Connect detection is Windows-only".to_string()),
        )
    }
}

pub fn detect_ea_games() -> (bool, Vec<RawPlatformGame>, Option<String>) {
    #[cfg(target_os = "windows")]
    {
        use winreg::enums::HKEY_LOCAL_MACHINE;
        use winreg::RegKey;

        let mut games = Vec::new();
        let mut seen = HashSet::new();
        let mut found_launcher = false;

        for reg_path in ["SOFTWARE\\WOW6432Node\\EA Games", "SOFTWARE\\EA Games"] {
            if let Ok(root) = RegKey::predef(HKEY_LOCAL_MACHINE).open_subkey(reg_path) {
                found_launcher = true;
                for key_name in root.enum_keys().flatten() {
                    let Ok(sub) = root.open_subkey(&key_name) else {
                        continue;
                    };
                    let Ok(install_dir) = sub.get_value::<String, _>("Install Dir") else {
                        continue;
                    };
                    let trimmed = install_dir.trim().trim_end_matches(['\\', '/']).to_string();
                    let p = Path::new(&trimmed);
                    if !p.is_dir() || !seen.insert(trimmed.to_lowercase()) {
                        continue;
                    }
                    let title = sub
                        .get_value::<String, _>("DisplayName")
                        .unwrap_or_else(|_| clean_title_from_name(&key_name));
                    let exe = pick_best_executable_in_folder(p, 3).map(|e| e.display().to_string());
                    let size_bytes = calculate_dir_size_bytes(p);

                    games.push(RawPlatformGame {
                        title,
                        platform: "ea".to_string(),
                        platform_app_id: key_name,
                        install_dir: trimmed,
                        executable_path: exe,
                        launch_uri: None,
                        size_bytes,
                        game_version: None,
                    });
                }
            }
        }

        if !found_launcher {
            return (
                false,
                Vec::new(),
                Some("EA App / EA Games registry entries not detected".to_string()),
            );
        }

        (true, games, None)
    }

    #[cfg(not(target_os = "windows"))]
    {
        (
            false,
            Vec::new(),
            Some("EA App detection is Windows-only".to_string()),
        )
    }
}

pub fn detect_xbox_games() -> (bool, Vec<RawPlatformGame>, Option<String>) {
    let roots = find_xbox_games_roots();
    if roots.is_empty() {
        return (
            false,
            Vec::new(),
            Some("No XboxGames library folder found across local drives".to_string()),
        );
    }

    let mut games = Vec::new();
    let mut seen = HashSet::new();

    for root in roots {
        let Ok(entries) = fs::read_dir(&root) else {
            continue;
        };
        for entry in entries.flatten() {
            let game_dir = entry.path();
            if !game_dir.is_dir() {
                continue;
            }
            let content_dir = game_dir.join("Content");
            let config_path = if content_dir.join("MicrosoftGame.config").is_file() {
                content_dir.join("MicrosoftGame.config")
            } else if game_dir.join("MicrosoftGame.config").is_file() {
                game_dir.join("MicrosoftGame.config")
            } else {
                continue;
            };

            let Ok(xml) = fs::read_to_string(&config_path) else {
                continue;
            };
            let folder_name = game_dir
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("Xbox Game");

            if let Some(parsed) = parse_microsoft_game_config(&xml, folder_name, &game_dir) {
                if seen.insert(parsed.platform_app_id.clone()) {
                    games.push(parsed);
                }
            }
        }
    }

    (true, games, None)
}

pub fn parse_microsoft_game_config(
    xml: &str,
    fallback_folder: &str,
    game_dir: &Path,
) -> Option<RawPlatformGame> {
    let identity_name =
        extract_xml_attr(xml, "Identity", "Name").unwrap_or_else(|| fallback_folder.to_string());
    let display_name = extract_xml_attr(xml, "ShellVisuals", "DefaultDisplayName")
        .filter(|s| !s.starts_with("ms-resource:"))
        .unwrap_or_else(|| clean_title_from_name(fallback_folder));
    let version = extract_xml_attr(xml, "Identity", "Version");
    let exe_rel = extract_xml_attr(xml, "Executable", "Name");

    let base_dir = if game_dir.join("Content").is_dir() {
        game_dir.join("Content")
    } else {
        game_dir.to_path_buf()
    };

    let executable_path = exe_rel
        .map(|rel| base_dir.join(rel).display().to_string())
        .or_else(|| {
            base_dir
                .is_dir()
                .then(|| pick_best_executable_in_folder(&base_dir, 3))
                .flatten()
                .map(|p| p.display().to_string())
        });

    let size_bytes = if game_dir.is_dir() {
        calculate_dir_size_bytes(game_dir)
    } else {
        0
    };

    Some(RawPlatformGame {
        title: if display_name.is_empty() {
            fallback_folder.to_string()
        } else {
            display_name
        },
        platform: "xbox".to_string(),
        platform_app_id: identity_name,
        install_dir: game_dir.display().to_string(),
        executable_path,
        launch_uri: None,
        size_bytes,
        game_version: version,
    })
}

fn find_xbox_games_roots() -> Vec<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        let mut roots = Vec::new();
        for drive in b'C'..=b'Z' {
            let candidate = PathBuf::from(format!("{}:\\XboxGames", drive as char));
            if candidate.is_dir() {
                roots.push(candidate);
            }
        }
        roots
    }

    #[cfg(not(target_os = "windows"))]
    {
        Vec::new()
    }
}

fn extract_xml_attr(xml: &str, tag: &str, attr: &str) -> Option<String> {
    let open_marker = format!("<{tag}");
    let mut search_from = 0;

    while let Some(rel_idx) = xml[search_from..].find(&open_marker) {
        let start_idx = search_from + rel_idx;
        let after_tag = start_idx + open_marker.len();
        let next_char = xml[after_tag..].chars().next();
        let is_exact_tag = matches!(next_char, Some(' ' | '\t' | '\n' | '\r' | '>' | '/'));
        if !is_exact_tag {
            search_from = after_tag;
            continue;
        }

        let rest = &xml[start_idx..];
        let end_idx = rest.find('>')?;
        let tag_slice = &rest[..end_idx];

        let attr_marker = format!("{attr}=\"");
        if let Some(attr_rel) = tag_slice.find(&attr_marker) {
            let attr_start = attr_rel + attr_marker.len();
            let after_attr = &tag_slice[attr_start..];
            let attr_end = after_attr.find('"')?;
            let value = after_attr[..attr_end].trim();
            if !value.is_empty() {
                return Some(value.to_string());
            }
        }
        search_from = start_idx + end_idx + 1;
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_xbox_microsoft_game_config_xml() {
        let xml = r#"
        <Game configVersion="1">
          <Identity Name="Microsoft.HiFiRush" Publisher="CN=Bethesda" Version="1.0.12.0" />
          <ExecutableList>
            <Executable Name="Hibiki\Binaries\WinGDK\Hi-Fi-RUSH.exe" Id="Game" />
          </ExecutableList>
          <ShellVisuals DefaultDisplayName="Hi-Fi RUSH" />
        </Game>
        "#;

        let parsed =
            parse_microsoft_game_config(xml, "Hi-Fi RUSH", Path::new("D:\\XboxGames\\Hi-Fi RUSH"))
                .expect("parse xbox config");

        assert_eq!(parsed.title, "Hi-Fi RUSH");
        assert_eq!(parsed.platform, "xbox");
        assert_eq!(parsed.platform_app_id, "Microsoft.HiFiRush");
        assert_eq!(parsed.game_version.as_deref(), Some("1.0.12.0"));
        assert!(parsed
            .executable_path
            .as_deref()
            .unwrap_or_default()
            .ends_with("Hi-Fi-RUSH.exe"));
    }
}
