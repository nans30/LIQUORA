use std::fs;
use std::path::{Path, PathBuf};

use chrono::Utc;
use tracing::debug;

pub fn ink_memory_dir(data_dir: &Path) -> PathBuf {
    data_dir.join("ink-memory")
}

pub fn build_capture_path(data_dir: &Path, game_id: &str, external_key: &str) -> PathBuf {
    let safe_game = sanitize_segment(game_id);
    let safe_key = sanitize_segment(external_key);
    let stamp = Utc::now().format("%Y%m%d_%H%M%S");
    ink_memory_dir(data_dir)
        .join(safe_game)
        .join(format!("{stamp}_{safe_key}.png"))
}

pub fn capture_trophy_screenshot(
    data_dir: &Path,
    game_id: &str,
    external_key: &str,
) -> Option<String> {
    let out_path = build_capture_path(data_dir, game_id, external_key);
    if let Some(parent) = out_path.parent() {
        if fs::create_dir_all(parent).is_err() {
            return None;
        }
    }

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        use std::process::Command;

        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let script = r#"
Add-Type -AssemblyName System.Windows.Forms
Add-Type -AssemblyName System.Drawing
$bounds = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
if ($bounds.Width -le 0 -or $bounds.Height -le 0) { exit 1 }
$bmp = New-Object System.Drawing.Bitmap($bounds.Width, $bounds.Height)
$g = [System.Drawing.Graphics]::FromImage($bmp)
$g.CopyFromScreen($bounds.Location, [System.Drawing.Point]::Empty, $bounds.Size)
$bmp.Save($env:LIQUORA_CAPTURE_OUT, [System.Drawing.Imaging.ImageFormat]::Png)
$g.Dispose()
$bmp.Dispose()
"#;

        let status = Command::new("powershell.exe")
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-WindowStyle",
                "Hidden",
                "-Command",
                script,
            ])
            .env("LIQUORA_CAPTURE_OUT", &out_path)
            .creation_flags(CREATE_NO_WINDOW)
            .status();

        match status {
            Ok(s) if s.success() && out_path.exists() => {
                return Some(out_path.to_string_lossy().to_string());
            }
            Ok(s) => {
                debug!(code = ?s.code(), "INK Memory screenshot capture skipped or failed");
            }
            Err(err) => {
                debug!(error = %err, "INK Memory screenshot command unavailable");
            }
        }
        None
    }

    #[cfg(not(target_os = "windows"))]
    {
        let _ = out_path;
        debug!("INK Memory screenshot capture currently targets Windows primary display");
        None
    }
}

fn sanitize_segment(raw: &str) -> String {
    let cleaned: String = raw
        .chars()
        .take(48)
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    if cleaned.is_empty() {
        "trophy".to_string()
    } else {
        cleaned
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn builds_safe_ink_memory_capture_path() {
        let dir = tempdir().expect("tmp");
        let path = build_capture_path(dir.path(), "game/123", "ACH:Boss#1");
        assert!(path.starts_with(ink_memory_dir(dir.path())));
        let file = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
        assert!(file.ends_with("_ACH_Boss_1.png"));
    }
}
