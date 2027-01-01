use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

use chrono::Utc;
use rusqlite::Connection;
use sha2::{Digest, Sha256};
use uuid::Uuid;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

use crate::db::queries::games::get_game_detail;
use crate::db::queries::vault::{delete_backup_record, get_backup_by_id, insert_backup_record};
use crate::error::{AppError, AppResult};
use crate::models::vault::{BackupVerifyResult, RestoreBackupReport, SaveBackupRecord};

pub fn vault_dir_from_data_dir(data_dir: &Path) -> PathBuf {
    data_dir.join("ink-vault")
}

pub fn compute_file_sha256(path: &Path) -> AppResult<String> {
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let read = file.read(&mut buf)?;
        if read == 0 {
            break;
        }
        hasher.update(&buf[..read]);
    }
    let digest = hasher.finalize();
    Ok(bytes_to_hex(&digest))
}

pub fn create_save_backup(
    conn: &Connection,
    data_dir: &Path,
    game_id: &str,
    label: Option<&str>,
) -> AppResult<SaveBackupRecord> {
    let game = get_game_detail(conn, game_id)?;
    let save_dir_str = game
        .save_game_dir
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| {
            AppError::Validation(
                "No save game location is configured for this game. Set or resolve it first."
                    .to_string(),
            )
        })?;

    let source_path = Path::new(save_dir_str);
    if !source_path.exists() {
        return Err(AppError::Validation(format!(
            "Configured save path does not exist on disk: {}",
            source_path.display()
        )));
    }

    let vault_root = vault_dir_from_data_dir(data_dir);
    let game_vault_dir = vault_root.join(sanitize_segment(&game.id));
    fs::create_dir_all(&game_vault_dir)?;

    let stamp = Utc::now().format("%Y%m%d_%H%M%S");
    let short_id = &Uuid::new_v4().to_string()[..8];
    let archive_path = game_vault_dir.join(format!("{stamp}_{short_id}.zip"));

    let archived_files = write_zip_archive(source_path, &archive_path)?;
    if archived_files == 0 {
        let _ = fs::remove_file(&archive_path);
        return Err(AppError::Validation(
            "Save directory is empty; nothing to back up.".to_string(),
        ));
    }

    let sha256 = compute_file_sha256(&archive_path)?;
    let size_bytes = fs::metadata(&archive_path)?.len() as i64;
    let final_label = label
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("Manual Backup");

    insert_backup_record(
        conn,
        game_id,
        final_label,
        &archive_path.to_string_lossy(),
        &sha256,
        size_bytes,
    )
}

pub fn verify_backup_integrity(
    conn: &Connection,
    backup_id: &str,
) -> AppResult<BackupVerifyResult> {
    let rec = get_backup_by_id(conn, backup_id)?;
    let path = Path::new(&rec.archive_path);
    if !path.exists() {
        return Ok(BackupVerifyResult {
            backup_id: rec.id,
            valid: false,
            expected_sha256: rec.sha256,
            actual_sha256: None,
            message: "Backup archive file is missing on disk.".to_string(),
        });
    }

    let actual = compute_file_sha256(path)?;
    let valid = actual.eq_ignore_ascii_case(&rec.sha256);
    Ok(BackupVerifyResult {
        backup_id: rec.id,
        valid,
        expected_sha256: rec.sha256,
        actual_sha256: Some(actual),
        message: if valid {
            "SHA-256 checksum matches archive on disk.".to_string()
        } else {
            "SHA-256 mismatch! Archive may be corrupted or modified.".to_string()
        },
    })
}

pub fn restore_save_backup(
    conn: &Connection,
    data_dir: &Path,
    backup_id: &str,
) -> AppResult<RestoreBackupReport> {
    let verify = verify_backup_integrity(conn, backup_id)?;
    if !verify.valid {
        return Err(AppError::Validation(format!(
            "Restore aborted: {}",
            verify.message
        )));
    }

    let backup = get_backup_by_id(conn, backup_id)?;
    let game = get_game_detail(conn, &backup.game_id)?;
    let target_str = game
        .save_game_dir
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| {
            AppError::Validation(
                "Target save_game_dir is not set for this game; cannot determine restore path."
                    .to_string(),
            )
        })?;
    let target_path = Path::new(target_str);

    // Automatic pre-restore safety snapshot if current save directory has files
    let mut safety_snapshot_id = None;
    let mut safety_snapshot_path = None;
    if target_path.exists() && path_has_any_file(target_path) {
        if let Ok(snap) = create_save_backup(
            conn,
            data_dir,
            &backup.game_id,
            Some("Auto safety snapshot before restore"),
        ) {
            safety_snapshot_id = Some(snap.id);
            safety_snapshot_path = Some(snap.archive_path);
        }
    }

    let restored_files_count = extract_zip_safely(Path::new(&backup.archive_path), target_path)?;

    Ok(RestoreBackupReport {
        restored_backup_id: backup.id,
        target_dir: target_str.to_string(),
        restored_files_count,
        safety_snapshot_id,
        safety_snapshot_path,
    })
}

pub fn delete_save_backup(conn: &Connection, data_dir: &Path, backup_id: &str) -> AppResult<()> {
    let removed = delete_backup_record(conn, backup_id)?;
    let vault_root = vault_dir_from_data_dir(data_dir);
    let archive = PathBuf::from(&removed.archive_path);
    if archive.starts_with(&vault_root) && archive.exists() {
        let _ = fs::remove_file(&archive);
    }
    Ok(())
}

fn write_zip_archive(source_path: &Path, dest_zip: &Path) -> AppResult<usize> {
    let file = File::create(dest_zip)?;
    let mut zip = ZipWriter::new(file);
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    let mut count = 0usize;

    if source_path.is_file() {
        let name = source_path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("save.dat");
        zip.start_file(name, options)
            .map_err(|e| AppError::Internal(format!("zip write error: {e}")))?;
        let mut src = File::open(source_path)?;
        io::copy(&mut src, &mut zip)?;
        count += 1;
    } else {
        add_dir_recursive(source_path, source_path, &mut zip, options, &mut count)?;
    }

    zip.finish()
        .map_err(|e| AppError::Internal(format!("zip finish error: {e}")))?;
    Ok(count)
}

fn add_dir_recursive<W: Write + io::Seek>(
    root: &Path,
    current: &Path,
    zip: &mut ZipWriter<W>,
    options: SimpleFileOptions,
    count: &mut usize,
) -> AppResult<()> {
    for entry in fs::read_dir(current)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_symlink() {
            continue;
        }
        let rel = path
            .strip_prefix(root)
            .map_err(|e| AppError::Internal(e.to_string()))?;
        let rel_str = rel.to_string_lossy().replace('\\', "/");

        if path.is_dir() {
            add_dir_recursive(root, &path, zip, options, count)?;
        } else if path.is_file() {
            zip.start_file(rel_str, options)
                .map_err(|e| AppError::Internal(format!("zip start_file failed: {e}")))?;
            let mut src = File::open(&path)?;
            io::copy(&mut src, zip)?;
            *count += 1;
        }
    }
    Ok(())
}

fn extract_zip_safely(archive_path: &Path, target_path: &Path) -> AppResult<usize> {
    let file = File::open(archive_path)?;
    let mut archive =
        ZipArchive::new(file).map_err(|e| AppError::Internal(format!("invalid zip: {e}")))?;

    let target_is_single_file = target_path.is_file();
    let extract_root = if target_is_single_file {
        target_path.parent().unwrap_or(target_path)
    } else {
        fs::create_dir_all(target_path)?;
        target_path
    };

    let mut extracted = 0usize;
    for i in 0..archive.len() {
        let mut entry = archive
            .by_index(i)
            .map_err(|e| AppError::Internal(format!("zip entry error: {e}")))?;

        let Some(safe_rel) = entry.enclosed_name() else {
            return Err(AppError::Validation(
                "Archive contains unsafe path traversal entry; restore blocked.".to_string(),
            ));
        };

        let out_path = extract_root.join(safe_rel);
        if entry.is_dir() {
            fs::create_dir_all(&out_path)?;
        } else {
            if let Some(parent) = out_path.parent() {
                fs::create_dir_all(parent)?;
            }
            let mut out_file = File::create(&out_path)?;
            io::copy(&mut entry, &mut out_file)?;
            extracted += 1;
        }
    }

    Ok(extracted)
}

fn path_has_any_file(path: &Path) -> bool {
    if path.is_file() {
        return true;
    }
    let Ok(entries) = fs::read_dir(path) else {
        return false;
    };
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_file() || (p.is_dir() && path_has_any_file(&p)) {
            return true;
        }
    }
    false
}

fn sanitize_segment(raw: &str) -> String {
    raw.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect()
}

fn bytes_to_hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        use std::fmt::Write;
        let _ = write!(&mut out, "{b:02x}");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::queries::games::insert_game;
    use crate::db::queries::vault::list_backups;
    use crate::db::Database;
    use crate::models::game::NewGameInput;
    use tempfile::tempdir;

    #[test]
    fn backs_up_verifies_sha256_blocks_corruption_and_restores_with_safety_snapshot() {
        let tmp = tempdir().expect("tmp");
        let data_dir = tmp.path().join("data");
        let save_dir = tmp.path().join("saves");
        fs::create_dir_all(save_dir.join("slot1")).expect("mkdir saves");
        fs::write(
            save_dir.join("slot1").join("profile.sav"),
            b"LEVEL=99;GOLD=5000",
        )
        .expect("write save");

        let db = Database::open_in_memory().expect("db");
        let game = db
            .with_conn(|conn| {
                insert_game(
                    conn,
                    &NewGameInput {
                        title: "Hollow Knight".to_string(),
                        platform: "local".to_string(),
                        platform_app_id: None,
                        executable_path: None,
                        install_dir: None,
                        launch_args: None,
                        emulator_profile_id: None,
                        rom_path: None,
                        launch_uri: None,
                        game_size_bytes: None,
                        description: None,
                        developer: None,
                        publisher: None,
                        release_date: None,
                        release_year: None,
                        genres: None,
                        game_version: None,
                        save_game_dir: Some(save_dir.to_string_lossy().to_string()),
                        cover_path: None,
                        banner_path: None,
                        logo_path: None,
                    },
                )
            })
            .expect("insert");

        // 1. Create backup & verify SHA-256
        let backup = db
            .with_conn(|conn| create_save_backup(conn, &data_dir, &game.id, Some("Before Boss")))
            .expect("create backup");
        assert!(Path::new(&backup.archive_path).exists());
        assert_eq!(backup.sha256.len(), 64);

        let verify_ok = db
            .with_conn(|conn| verify_backup_integrity(conn, &backup.id))
            .expect("verify ok");
        assert!(verify_ok.valid);

        // 2. Overwrite save on disk, then restore -> safety snapshot created + original restored!
        fs::write(
            save_dir.join("slot1").join("profile.sav"),
            b"CORRUPTED_SAVE",
        )
        .expect("overwrite save");

        let restore_rep = db
            .with_conn(|conn| restore_save_backup(conn, &data_dir, &backup.id))
            .expect("restore");
        assert_eq!(restore_rep.restored_files_count, 1);
        assert!(restore_rep.safety_snapshot_id.is_some());

        let restored_bytes =
            fs::read(save_dir.join("slot1").join("profile.sav")).expect("read restored");
        assert_eq!(restored_bytes, b"LEVEL=99;GOLD=5000");

        let all_backups = db
            .with_conn(|conn| list_backups(conn, Some(&game.id)))
            .expect("list");
        assert_eq!(all_backups.len(), 2);

        // 3. Tampering with archive fails SHA-256 check and aborts restore
        fs::write(&backup.archive_path, b"tampered bytes").expect("tamper");
        let verify_bad = db
            .with_conn(|conn| verify_backup_integrity(conn, &backup.id))
            .expect("verify bad");
        assert!(!verify_bad.valid);

        let restore_err = db
            .with_conn(|conn| restore_save_backup(conn, &data_dir, &backup.id))
            .expect_err("tampered archive must abort restore");
        assert_eq!(restore_err.code(), "VALIDATION_ERROR");
    }
}
