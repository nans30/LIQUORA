use std::path::Path;
use std::process::Command;

use rusqlite::Connection;
use tracing::info;

use crate::db::queries::{emulators, games};
use crate::error::{AppError, AppResult};
use crate::models::game::LaunchResult;

const ALLOWED_URI_SCHEMES: &[&str] = &[
    "steam://",
    "com.epicgames.launcher://",
    "uplay://",
    "origin2://",
    "origin://",
    "goggalaxy://",
    "xbox://",
    "battlenet://",
    "heroic://",
    "lutris://",
];

pub fn launch_game(conn: &Connection, id: &str) -> AppResult<LaunchResult> {
    let detail = games::get_game_detail(conn, id)?;

    // 1. Emulator + ROM profile launch
    if let Some(emu_id) = detail.emulator_profile_id.as_deref() {
        let profile = emulators::get_emulator_profile(conn, emu_id)?;
        let emu_path = Path::new(&profile.executable_path);
        if !emu_path.exists() {
            return Err(AppError::NotFound(format!(
                "Emulator executable not found: {}",
                profile.executable_path
            )));
        }
        let rom_str = detail.rom_path.as_deref().ok_or_else(|| {
            AppError::Validation(
                "No ROM file configured for this emulator game. Edit Game Details to select a ROM."
                    .to_string(),
            )
        })?;
        let rom_path = Path::new(rom_str);
        if !rom_path.exists() {
            mark_missing(conn, id)?;
            return Err(AppError::NotFound(format!(
                "ROM file not found on disk: {rom_str}"
            )));
        }

        let mut cmd = Command::new(emu_path);
        let template_args = expand_emulator_args(
            &profile.default_args_template,
            rom_str,
            detail.launch_args.as_deref(),
        );
        for arg in template_args {
            cmd.arg(arg);
        }

        if let Some(work_dir) = detail
            .working_dir
            .as_deref()
            .or(profile.working_dir.as_deref())
        {
            let dir = Path::new(work_dir);
            if dir.is_dir() {
                cmd.current_dir(dir);
            }
        } else if let Some(parent) = emu_path.parent() {
            if parent.is_dir() {
                cmd.current_dir(parent);
            }
        }

        let child = cmd.spawn()?;
        let pid = child.id();
        games::touch_game_last_played(conn, id)?;

        info!(
            game_id = %id,
            emulator = %profile.name,
            pid = pid,
            "Launched emulator ROM"
        );
        return Ok(LaunchResult {
            game_id: id.to_string(),
            launched: true,
            process_id: Some(pid),
            message: format!("Launched {} via {}", detail.title, profile.name),
        });
    }

    // 2. Platform URI launch (respects official Steam/Epic/GOG/Ubisoft/EA launchers)
    if let Some(uri) = detail
        .launch_uri
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        validate_launch_uri(uri)?;
        open_uri(uri)?;
        games::touch_game_last_played(conn, id)?;
        info!(game_id = %id, uri = %uri, "Launched game via platform URI");
        return Ok(LaunchResult {
            game_id: id.to_string(),
            launched: true,
            process_id: None,
            message: format!("Requested official launcher for {}", detail.title),
        });
    }

    // 3. Direct executable launch
    let exe_str = detail.executable_path.as_deref().ok_or_else(|| {
        AppError::Validation(
            "No executable path, emulator ROM, or platform URI configured. Edit Game Details to attach one."
                .to_string(),
        )
    })?;

    let exe_path = Path::new(exe_str);
    if !exe_path.exists() {
        mark_missing(conn, id)?;
        return Err(AppError::NotFound(format!(
            "Executable not found on disk (marked Missing): {exe_str}"
        )));
    }

    let mut cmd = Command::new(exe_path);
    if let Some(args_str) = detail.launch_args.as_deref() {
        for arg in split_launch_args(args_str) {
            cmd.arg(arg);
        }
    }

    if let Some(work_dir) = detail
        .working_dir
        .as_deref()
        .or(detail.install_dir.as_deref())
    {
        let dir_path = Path::new(work_dir);
        if dir_path.is_dir() {
            cmd.current_dir(dir_path);
        }
    } else if let Some(parent) = exe_path.parent() {
        if parent.is_dir() {
            cmd.current_dir(parent);
        }
    }

    let child = cmd.spawn()?;
    let pid = child.id();
    games::touch_game_last_played(conn, id)?;

    info!(game_id = %id, title = %detail.title, pid = pid, "Launched game executable");

    Ok(LaunchResult {
        game_id: id.to_string(),
        launched: true,
        process_id: Some(pid),
        message: format!("Launched {}", detail.title),
    })
}

fn mark_missing(conn: &Connection, id: &str) -> AppResult<()> {
    conn.execute(
        "UPDATE games SET status = 'missing' WHERE id = ?1",
        rusqlite::params![id],
    )?;
    Ok(())
}

pub fn validate_launch_uri(uri: &str) -> AppResult<()> {
    let lower = uri.to_lowercase();
    if !ALLOWED_URI_SCHEMES
        .iter()
        .any(|scheme| lower.starts_with(scheme))
    {
        return Err(AppError::Validation(format!(
            "unsupported launch URI scheme '{uri}'; allowed prefixes: steam://, com.epicgames.launcher://, uplay://, goggalaxy://, origin://, xbox://"
        )));
    }
    Ok(())
}

fn open_uri(uri: &str) -> AppResult<()> {
    #[cfg(target_os = "windows")]
    {
        Command::new("cmd").args(["/C", "start", "", uri]).spawn()?;
    }

    #[cfg(target_os = "linux")]
    {
        Command::new("xdg-open").arg(uri).spawn()?;
    }

    #[cfg(target_os = "macos")]
    {
        Command::new("open").arg(uri).spawn()?;
    }

    Ok(())
}

pub fn expand_emulator_args(
    template: &str,
    rom_path: &str,
    extra_game_args: Option<&str>,
) -> Vec<String> {
    let mut args = Vec::new();
    let has_placeholder = template.contains("{rom}");

    for token in split_launch_args(template) {
        if token.contains("{rom}") {
            args.push(token.replace("{rom}", rom_path));
        } else {
            args.push(token);
        }
    }

    if let Some(extra) = extra_game_args {
        for token in split_launch_args(extra) {
            args.push(token);
        }
    }

    if !has_placeholder {
        args.push(rom_path.to_string());
    }

    args
}

pub fn split_launch_args(raw: &str) -> Vec<String> {
    let mut args = Vec::new();
    let mut current = String::new();
    let mut in_quotes = false;

    for ch in raw.chars() {
        match ch {
            '"' => in_quotes = !in_quotes,
            c if c.is_whitespace() && !in_quotes => {
                if !current.is_empty() {
                    args.push(std::mem::take(&mut current));
                }
            }
            other => current.push(other),
        }
    }
    if !current.is_empty() {
        args.push(current);
    }
    args
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_launch_args_preserving_quoted_values() {
        let parsed = split_launch_args("-windowed -dx12 --save-dir \"D:\\My Games\\Saves\"");
        assert_eq!(
            parsed,
            vec!["-windowed", "-dx12", "--save-dir", "D:\\My Games\\Saves"]
        );
    }

    #[test]
    fn expands_emulator_rom_template_with_extra_args() {
        let args = expand_emulator_args(
            "-fullscreen -- \"{rom}\"",
            "D:\\ROMs\\PS2\\Shadow.chd",
            Some("-fastboot"),
        );
        assert_eq!(
            args,
            vec![
                "-fullscreen",
                "--",
                "D:\\ROMs\\PS2\\Shadow.chd",
                "-fastboot"
            ]
        );

        let fallback = expand_emulator_args("-batch", "D:\\ROMs\\game.iso", None);
        assert_eq!(fallback, vec!["-batch", "D:\\ROMs\\game.iso"]);
    }

    #[test]
    fn validates_allowed_platform_launch_uris() {
        assert!(validate_launch_uri("steam://rungameid/367520").is_ok());
        assert!(validate_launch_uri("com.epicgames.launcher://apps/Hades?action=launch").is_ok());
        assert!(validate_launch_uri("javascript:alert(1)").is_err());
    }
}
