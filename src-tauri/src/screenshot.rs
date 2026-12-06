// ===========================================================================
// Where a screenshot goes. mpv writes the PNG itself (`screenshot-to-file`);
// this only picks the folder — the one from Settings, else the download
// folder — makes sure it exists, and finds a name that isn't taken yet, so a
// second shot of the same second never overwrites the first.
// ===========================================================================

use std::path::{Path, PathBuf};
use tauri::AppHandle;

/// Characters Windows won't have in a file name, and control characters.
fn clean(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| if "<>:\"/\\|?*".contains(c) || c.is_control() { '_' } else { c })
        .collect();
    // No trailing dots or spaces on Windows, and keep it a sane length.
    let trimmed = cleaned.trim().trim_end_matches(['.', ' ']).to_string();
    let short: String = trimmed.chars().take(120).collect();
    if short.is_empty() { "Screenshot".into() } else { short }
}

/// `dir/stem.png`, or `dir/stem (2).png`, `(3)`… — the first that's free.
fn free_name(dir: &Path, stem: &str) -> PathBuf {
    let first = dir.join(format!("{stem}.png"));
    if !first.exists() {
        return first;
    }
    (2..10_000)
        .map(|n| dir.join(format!("{stem} ({n}).png")))
        .find(|p| !p.exists())
        .unwrap_or(first)
}

/// The full path the next screenshot should be written to.
///
/// `dir` is the folder chosen in Settings (or the download folder); when it's
/// missing or empty, the engine's default download folder is used. The folder
/// is created if needed.
#[tauri::command]
pub async fn screenshot_path(app: AppHandle, dir: Option<String>, name: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let folder = dir
            .filter(|d| !d.trim().is_empty())
            .map(PathBuf::from)
            .or_else(|| crate::engine::default_download_dir(&app))
            .ok_or_else(|| "no folder to save the screenshot in".to_string())?;
        std::fs::create_dir_all(&folder)
            .map_err(|e| format!("couldn't use {}: {e}", folder.display()))?;
        Ok(free_name(&folder, &clean(&name)).to_string_lossy().to_string())
    })
    .await
    .map_err(|e| format!("screenshot task failed: {e}"))?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_is_made_safe_for_windows() {
        assert_eq!(clean("Film: Part 1/2 *final*?"), "Film_ Part 1_2 _final__");
        assert_eq!(clean("  trailing dots... "), "trailing dots");
        assert_eq!(clean(""), "Screenshot");
    }

    #[test]
    fn a_second_shot_never_overwrites_the_first() {
        let dir = std::env::temp_dir().join(format!("prev-shot-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let a = free_name(&dir, "clip 0-01-02");
        assert_eq!(a.file_name().unwrap(), "clip 0-01-02.png");
        std::fs::write(&a, b"x").unwrap();
        let b = free_name(&dir, "clip 0-01-02");
        assert_eq!(b.file_name().unwrap(), "clip 0-01-02 (2).png");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
