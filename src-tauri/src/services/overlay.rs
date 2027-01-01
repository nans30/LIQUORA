use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

use crate::error::{AppError, AppResult};
use crate::models::sync::InkOverlayStatus;

pub const OVERLAY_LABEL: &str = "ink-overlay";
pub const OVERLAY_SHORTCUT: &str = "Ctrl+Shift+O";

pub fn get_overlay_status(app: &AppHandle) -> InkOverlayStatus {
    let visible = app
        .get_webview_window(OVERLAY_LABEL)
        .and_then(|w| w.is_visible().ok())
        .unwrap_or(false);
    InkOverlayStatus {
        visible,
        shortcut: OVERLAY_SHORTCUT.to_string(),
    }
}

pub fn toggle_overlay(app: &AppHandle) -> AppResult<InkOverlayStatus> {
    if let Some(window) = app.get_webview_window(OVERLAY_LABEL) {
        let is_vis = window.is_visible().unwrap_or(false);
        if is_vis {
            let _ = window.hide();
            return Ok(InkOverlayStatus {
                visible: false,
                shortcut: OVERLAY_SHORTCUT.to_string(),
            });
        } else {
            let _ = window.show();
            let _ = window.set_always_on_top(true);
            return Ok(InkOverlayStatus {
                visible: true,
                shortcut: OVERLAY_SHORTCUT.to_string(),
            });
        }
    }

    let url = WebviewUrl::App("index.html?view=overlay".into());
    let window = WebviewWindowBuilder::new(app, OVERLAY_LABEL, url)
        .title("INK Overlay")
        .inner_size(380.0, 210.0)
        .position(24.0, 24.0)
        .decorations(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .resizable(false)
        .focused(false)
        .build()
        .map_err(|e| AppError::Internal(format!("Unable to open INK Overlay window: {e}")))?;

    let _ = window.show();

    Ok(InkOverlayStatus {
        visible: true,
        shortcut: OVERLAY_SHORTCUT.to_string(),
    })
}
