use std::collections::hash_map::DefaultHasher;
use std::fs;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};

use crate::error::{AppError, AppResult};

pub fn artwork_root(cache_dir: &Path) -> PathBuf {
    cache_dir.join("artwork")
}

pub async fn download_and_cache_artwork(
    client: &reqwest::Client,
    cache_dir: &Path,
    game_id: &str,
    kind: &str,
    remote_url: &str,
) -> AppResult<PathBuf> {
    let dir = artwork_root(cache_dir).join(game_id);
    fs::create_dir_all(&dir)?;

    let mut hasher = DefaultHasher::new();
    remote_url.hash(&mut hasher);
    let url_hash = format!("{:016x}", hasher.finish());
    let ext = infer_extension(remote_url);
    let target = dir.join(format!("{kind}_{url_hash}.{ext}"));

    if target.is_file() && fs::metadata(&target).map(|m| m.len() > 0).unwrap_or(false) {
        return Ok(target);
    }

    let resp = client
        .get(remote_url)
        .send()
        .await
        .map_err(|e| AppError::Internal(format!("Artwork download failed: {e}")))?;

    if !resp.status().is_success() {
        return Err(AppError::Internal(format!(
            "Artwork server returned HTTP {}",
            resp.status()
        )));
    }

    if let Some(ct) = resp
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
    {
        if !ct.to_lowercase().starts_with("image/")
            && !ct.to_lowercase().starts_with("application/octet-stream")
        {
            return Err(AppError::Internal(format!(
                "Artwork URL returned non-image content-type: {ct}"
            )));
        }
    }

    let bytes = resp
        .bytes()
        .await
        .map_err(|e| AppError::Internal(format!("Artwork read failed: {e}")))?;
    if bytes.is_empty() {
        return Err(AppError::Internal(
            "Downloaded artwork file was empty".to_string(),
        ));
    }

    fs::write(&target, &bytes)?;
    Ok(target)
}

pub fn inspect_artwork_cache(cache_dir: &Path) -> (u64, usize) {
    let root = artwork_root(cache_dir);
    if !root.is_dir() {
        return (0, 0);
    }

    let mut total_bytes: u64 = 0;
    let mut file_count: usize = 0;
    let mut stack = vec![root];

    while let Some(dir) = stack.pop() {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let Ok(meta) = entry.metadata() else {
                continue;
            };
            if meta.is_file() {
                total_bytes = total_bytes.saturating_add(meta.len());
                file_count += 1;
            } else if meta.is_dir() {
                stack.push(entry.path());
            }
        }
    }

    (total_bytes, file_count)
}

pub fn clear_artwork_cache(cache_dir: &Path) -> AppResult<usize> {
    let (_, count) = inspect_artwork_cache(cache_dir);
    let root = artwork_root(cache_dir);
    if root.is_dir() {
        fs::remove_dir_all(&root)?;
    }
    Ok(count)
}

fn infer_extension(url: &str) -> &'static str {
    let path_part = url.split('?').next().unwrap_or(url).to_lowercase();
    if path_part.ends_with(".png") {
        "png"
    } else if path_part.ends_with(".webp") {
        "webp"
    } else if path_part.ends_with(".avif") {
        "avif"
    } else {
        "jpg"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn inspects_and_clears_artwork_disk_cache() {
        let dir = tempdir().expect("tempdir");
        let game_dir = artwork_root(dir.path()).join("game-1");
        fs::create_dir_all(&game_dir).expect("mkdir");
        fs::write(game_dir.join("cover_abc.jpg"), vec![1u8; 2048]).expect("write");

        let (bytes, files) = inspect_artwork_cache(dir.path());
        assert_eq!(bytes, 2048);
        assert_eq!(files, 1);

        let removed = clear_artwork_cache(dir.path()).expect("clear");
        assert_eq!(removed, 1);
        assert_eq!(inspect_artwork_cache(dir.path()), (0, 0));
    }
}
