use std::fs;
#[cfg(target_os = "windows")]
use std::fs::OpenOptions;
#[cfg(target_os = "windows")]
use std::io::{Read, Write};
use std::path::PathBuf;
use std::sync::Mutex;

#[cfg(target_os = "windows")]
use serde_json::json;
#[cfg(target_os = "windows")]
use tracing::{debug, info};

#[cfg(target_os = "windows")]
use crate::error::AppError;
use crate::error::AppResult;

const DEFAULT_DISCORD_APP_ID: &str = "1324501928374650912";
const PORTABLE_FLAG_NAME: &str = "portable.flag";

pub fn portable_flag_path() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.join(PORTABLE_FLAG_NAME)))
        .unwrap_or_else(|| PathBuf::from(PORTABLE_FLAG_NAME))
}

pub fn is_portable_mode_active() -> bool {
    if std::env::var("LIQUORA_PORTABLE")
        .ok()
        .map(|v| matches!(v.trim(), "1" | "true" | "TRUE"))
        .unwrap_or(false)
    {
        return true;
    }
    portable_flag_path().exists()
}

pub fn set_portable_mode_flag(enabled: bool) -> AppResult<bool> {
    let flag = portable_flag_path();
    if enabled {
        fs::write(&flag, "LIQUORA portable data mode enabled\n")?;
    } else if flag.exists() {
        fs::remove_file(&flag)?;
    }
    Ok(is_portable_mode_active())
}

pub fn get_os_auto_start_enabled() -> bool {
    #[cfg(target_os = "windows")]
    {
        use winreg::enums::HKEY_CURRENT_USER;
        use winreg::RegKey;
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        if let Ok(run_key) = hkcu.open_subkey(r"Software\Microsoft\Windows\CurrentVersion\Run") {
            let val: Result<String, _> = run_key.get_value("LIQUORA");
            return val.map(|s| !s.trim().is_empty()).unwrap_or(false);
        }
        false
    }

    #[cfg(not(target_os = "windows"))]
    {
        linux_autostart_file().map(|p| p.exists()).unwrap_or(false)
    }
}

pub fn apply_os_auto_start(enabled: bool) -> AppResult<bool> {
    #[cfg(target_os = "windows")]
    {
        use winreg::enums::{HKEY_CURRENT_USER, KEY_SET_VALUE};
        use winreg::RegKey;

        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let run_key = hkcu
            .open_subkey_with_flags(
                r"Software\Microsoft\Windows\CurrentVersion\Run",
                KEY_SET_VALUE,
            )
            .map_err(|e| AppError::Internal(format!("Unable to open Windows Run key: {e}")))?;

        if enabled {
            let exe = std::env::current_exe()
                .map_err(|e| AppError::Internal(format!("Unable to resolve executable: {e}")))?;
            let cmd = format!("\"{}\"", exe.to_string_lossy());
            run_key
                .set_value("LIQUORA", &cmd)
                .map_err(|e| AppError::Internal(format!("Failed to write startup entry: {e}")))?;
            info!(exe = %exe.display(), "Enabled Windows auto-start for LIQUORA");
        } else {
            let _ = run_key.delete_value("LIQUORA");
            info!("Disabled Windows auto-start for LIQUORA");
        }
        Ok(enabled)
    }

    #[cfg(not(target_os = "windows"))]
    {
        let Some(desktop_file) = linux_autostart_file() else {
            return Ok(false);
        };
        if enabled {
            if let Some(parent) = desktop_file.parent() {
                fs::create_dir_all(parent)?;
            }
            let exe = std::env::current_exe()?;
            let content = format!(
                "[Desktop Entry]\nType=Application\nName=LIQUORA\nExec=\"{}\"\nX-GNOME-Autostart-enabled=true\n",
                exe.to_string_lossy()
            );
            fs::write(&desktop_file, content)?;
        } else if desktop_file.exists() {
            fs::remove_file(&desktop_file)?;
        }
        Ok(enabled)
    }
}

#[cfg(not(target_os = "windows"))]
fn linux_autostart_file() -> Option<PathBuf> {
    std::env::var("HOME")
        .ok()
        .map(|h| PathBuf::from(h).join(".config/autostart/liquora.desktop"))
}

pub struct DiscordRpcManager {
    connected: Mutex<bool>,
}

impl Default for DiscordRpcManager {
    fn default() -> Self {
        Self::new()
    }
}

impl DiscordRpcManager {
    pub fn new() -> Self {
        Self {
            connected: Mutex::new(false),
        }
    }

    pub fn is_connected(&self) -> bool {
        self.connected.lock().map(|g| *g).unwrap_or(false)
    }

    pub fn update_activity(
        &self,
        enabled: bool,
        game_title: Option<&str>,
        state_text: &str,
    ) -> bool {
        if !enabled {
            if let Ok(mut guard) = self.connected.lock() {
                *guard = false;
            }
            return false;
        }

        let client_id = std::env::var("DISCORD_CLIENT_ID")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| DEFAULT_DISCORD_APP_ID.to_string());

        let ok = send_discord_ipc_presence(&client_id, game_title, state_text);
        if let Ok(mut guard) = self.connected.lock() {
            *guard = ok;
        }
        ok
    }
}

pub fn encode_discord_ipc_frame(opcode: u32, payload: &serde_json::Value) -> Vec<u8> {
    let body = serde_json::to_vec(payload).unwrap_or_default();
    let mut frame = Vec::with_capacity(8 + body.len());
    frame.extend_from_slice(&opcode.to_le_bytes());
    frame.extend_from_slice(&(body.len() as u32).to_le_bytes());
    frame.extend_from_slice(&body);
    frame
}

fn send_discord_ipc_presence(client_id: &str, game_title: Option<&str>, state_text: &str) -> bool {
    #[cfg(target_os = "windows")]
    {
        for idx in 0..10 {
            let pipe_path = format!(r"\\.\pipe\discord-ipc-{idx}");
            let Ok(mut pipe) = OpenOptions::new().read(true).write(true).open(&pipe_path) else {
                continue;
            };

            let handshake = encode_discord_ipc_frame(0, &json!({ "v": 1, "client_id": client_id }));
            if pipe.write_all(&handshake).is_err() {
                continue;
            }
            let mut header = [0u8; 8];
            if pipe.read_exact(&mut header).is_err() {
                continue;
            }
            let resp_len =
                u32::from_le_bytes([header[4], header[5], header[6], header[7]]) as usize;
            if resp_len <= 64 * 1024 {
                let mut discard = vec![0u8; resp_len];
                let _ = pipe.read_exact(&mut discard);
            }

            let details = game_title
                .map(|t| format!("Playing {t}"))
                .unwrap_or_else(|| "LIQUORA Game Hub".to_string());
            let pid = std::process::id();
            let nonce = format!("liquora-{pid}");
            let activity_payload = json!({
                "cmd": "SET_ACTIVITY",
                "args": {
                    "pid": pid,
                    "activity": {
                        "details": details,
                        "state": state_text,
                        "assets": {
                            "large_text": "LIQUORA - All Your Games. One Flow."
                        }
                    }
                },
                "nonce": nonce
            });
            let frame = encode_discord_ipc_frame(1, &activity_payload);
            if pipe.write_all(&frame).is_ok() {
                debug!(pipe = %pipe_path, details = %details, "Updated Discord Rich Presence");
                return true;
            }
        }
        false
    }

    #[cfg(not(target_os = "windows"))]
    {
        let _ = (client_id, game_title, state_text);
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn encodes_discord_ipc_binary_frame_with_little_endian_header() {
        let payload = json!({ "v": 1, "client_id": "12345" });
        let frame = encode_discord_ipc_frame(0, &payload);
        assert!(frame.len() > 8);
        let opcode = u32::from_le_bytes([frame[0], frame[1], frame[2], frame[3]]);
        let len = u32::from_le_bytes([frame[4], frame[5], frame[6], frame[7]]) as usize;
        assert_eq!(opcode, 0);
        assert_eq!(len, frame.len() - 8);
    }
}
