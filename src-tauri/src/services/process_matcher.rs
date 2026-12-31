use std::path::Path;

const EXCLUDED_LAUNCHER_BINARIES: &[&str] = &[
    "steam.exe",
    "steam",
    "steamwebhelper.exe",
    "steamservice.exe",
    "gameoverlayui.exe",
    "epicgameslauncher.exe",
    "epicwebhelper.exe",
    "eosoverlayrenderer-win64-shipping.exe",
    "eosoverlayrenderer-win32-shipping.exe",
    "upc.exe",
    "ubisoftconnect.exe",
    "ubisoftgamelauncher.exe",
    "ubisoftgamelauncher64.exe",
    "eadesktop.exe",
    "eabackgroundservice.exe",
    "ealocalhostsvc.exe",
    "origin.exe",
    "originwebhelperservice.exe",
    "galaxyclient.exe",
    "galaxyclientservice.exe",
    "galaxycommunication.exe",
    "xboxpcapp.exe",
    "gamingservices.exe",
    "battle.net.exe",
    "agent.exe",
    "riotclientservices.exe",
    "riotclientux.exe",
    "riotclientuxrender.exe",
    "easyanticheat.exe",
    "easyanticheat_eos.exe",
    "beservice.exe",
    "bedaisy.exe",
    "vgc.exe",
    "vgtray.exe",
    "crashpad_handler.exe",
    "unitycrashhandler64.exe",
    "unitycrashhandler32.exe",
    "crashreportclient.exe",
    "liquora.exe",
    "liquora",
];

const EXCLUDED_NAME_SUBSTRINGS: &[&str] = &[
    "webhelper",
    "crashhandler",
    "crashreport",
    "easyanticheat",
    "battleye",
    "vcredist",
    "unins000",
    "uninstall",
    "updater",
];

#[derive(Debug, Clone)]
pub struct RunningProcessInfo {
    pub pid: u32,
    pub name: String,
    pub exe_path: Option<String>,
}

#[derive(Debug, Clone)]
pub struct TrackableGameTarget {
    pub game_id: String,
    pub title: String,
    pub platform: String,
    pub executable_path: Option<String>,
    pub install_dir: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatchedProcess {
    pub game_id: String,
    pub title: String,
    pub platform: String,
    pub pid: u32,
    pub process_name: String,
}

pub fn normalize_path(raw: &str) -> String {
    raw.trim().replace('/', "\\").to_lowercase()
}

pub fn is_excluded_launcher_process(process_name: &str) -> bool {
    let lower = process_name.trim().to_lowercase();
    if EXCLUDED_LAUNCHER_BINARIES.contains(&lower.as_str()) {
        return true;
    }
    EXCLUDED_NAME_SUBSTRINGS
        .iter()
        .any(|substr| lower.contains(substr))
}

pub fn match_running_processes(
    processes: &[RunningProcessInfo],
    targets: &[TrackableGameTarget],
) -> Vec<MatchedProcess> {
    let mut matches = Vec::new();

    for target in targets {
        let target_exe_norm = target
            .executable_path
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .map(normalize_path);
        let target_exe_name = target
            .executable_path
            .as_deref()
            .and_then(|p| Path::new(p).file_name())
            .and_then(|n| n.to_str())
            .map(|n| n.to_lowercase());
        let target_dir_norm = target
            .install_dir
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .map(|d| {
                let mut n = normalize_path(d);
                if !n.ends_with('\\') {
                    n.push('\\');
                }
                n
            });

        let matched = processes.iter().find(|proc_info| {
            if is_excluded_launcher_process(&proc_info.name) {
                return false;
            }

            if let (Some(ref want_exe), Some(ref got_exe)) = (&target_exe_norm, &proc_info.exe_path)
            {
                if normalize_path(got_exe) == *want_exe {
                    return true;
                }
            }

            if let (Some(ref want_dir), Some(ref got_exe)) = (&target_dir_norm, &proc_info.exe_path)
            {
                let got_norm = normalize_path(got_exe);
                if got_norm.starts_with(want_dir) {
                    let proc_lower = proc_info.name.to_lowercase();
                    // Ignore generic launcher stubs inside install_dir if another main exe exists
                    if !proc_lower.contains("launcher") && !proc_lower.contains("setup") {
                        return true;
                    }
                }
            }

            if let Some(ref want_name) = target_exe_name {
                if proc_info.name.to_lowercase() == *want_name {
                    return true;
                }
            }

            false
        });

        if let Some(proc_info) = matched {
            matches.push(MatchedProcess {
                game_id: target.game_id.clone(),
                title: target.title.clone(),
                platform: target.platform.clone(),
                pid: proc_info.pid,
                process_name: proc_info.name.clone(),
            });
        }
    }

    matches
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn excludes_platform_launchers_and_matches_real_external_games() {
        assert!(is_excluded_launcher_process("steam.exe"));
        assert!(is_excluded_launcher_process("EpicGamesLauncher.exe"));
        assert!(is_excluded_launcher_process("EADesktop.exe"));
        assert!(is_excluded_launcher_process("UbisoftConnect.exe"));
        assert!(is_excluded_launcher_process("GalaxyClient.exe"));
        assert!(is_excluded_launcher_process("EasyAntiCheat_EOS.exe"));
        assert!(!is_excluded_launcher_process("hollow_knight.exe"));

        let processes = vec![
            RunningProcessInfo {
                pid: 100,
                name: "steam.exe".to_string(),
                exe_path: Some("C:\\Program Files (x86)\\Steam\\steam.exe".to_string()),
            },
            RunningProcessInfo {
                pid: 101,
                name: "EpicGamesLauncher.exe".to_string(),
                exe_path: Some(
                    "C:\\Program Files\\Epic Games\\Launcher\\EpicGamesLauncher.exe".to_string(),
                ),
            },
            RunningProcessInfo {
                pid: 202,
                name: "hollow_knight.exe".to_string(),
                exe_path: Some("D:\\Games\\Hollow Knight\\hollow_knight.exe".to_string()),
            },
            RunningProcessInfo {
                pid: 303,
                name: "UnityCrashHandler64.exe".to_string(),
                exe_path: Some("D:\\Games\\Hollow Knight\\UnityCrashHandler64.exe".to_string()),
            },
        ];

        let targets = vec![TrackableGameTarget {
            game_id: "g-hk".to_string(),
            title: "Hollow Knight".to_string(),
            platform: "steam".to_string(),
            executable_path: Some("D:\\Games\\Hollow Knight\\hollow_knight.exe".to_string()),
            install_dir: Some("D:\\Games\\Hollow Knight".to_string()),
        }];

        let matched = match_running_processes(&processes, &targets);
        assert_eq!(matched.len(), 1);
        assert_eq!(matched[0].game_id, "g-hk");
        assert_eq!(matched[0].pid, 202);
    }
}
