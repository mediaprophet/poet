//! Host bridge — clipboard, persistent local storage, checkpoints, timers.
//!
//! `wasm32`: real browser DOM calls (`localStorage`, `navigator.clipboard`).
//! Native: disk-backed storage under `~/.webizen/poet/storage/`, native OS clipboard
//! with in-process fallback, and native `.hcf`/`.ttl` file export.
//!
//! Copyright (c) 2026 Timothy Charles Holborn. All rights reserved.

use super::store::Workbench;
use aether::prelude::*;
#[cfg(not(target_arch = "wasm32"))]
use std::path::PathBuf;
#[cfg(not(target_arch = "wasm32"))]
use std::sync::{Mutex, OnceLock};

#[cfg(not(target_arch = "wasm32"))]
fn native_clipboard_buf() -> &'static Mutex<String> {
    static BUF: OnceLock<Mutex<String>> = OnceLock::new();
    BUF.get_or_init(|| Mutex::new(String::new()))
}

#[cfg(not(target_arch = "wasm32"))]
pub fn native_poet_data_dir() -> PathBuf {
    let base = std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    base.join(".webizen").join("poet")
}

#[cfg(not(target_arch = "wasm32"))]
fn native_storage_path(key: &str) -> PathBuf {
    let safe: String = key
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
        .collect();
    native_poet_data_dir().join("storage").join(format!("{safe}.txt"))
}

/// Async sleep helper without external timer crates.
pub async fn sleep_ms(ms: u32) {
    #[cfg(target_arch = "wasm32")]
    {
        let promise = js_sys::Promise::new(&mut |resolve, _reject| {
            if let Some(win) = web_sys::window() {
                let _ = win.set_timeout_with_callback_and_timeout_and_arguments_0(
                    &resolve,
                    ms as i32,
                );
            }
        });
        let _ = wasm_bindgen_futures::JsFuture::from(promise).await;
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::thread::sleep(std::time::Duration::from_millis(ms as u64));
    }
}

/// Copy text to the OS clipboard (and native in-process clipboard buffer).
pub fn copy_to_clipboard(text: String) {
    #[cfg(target_arch = "wasm32")]
    {
        wasm_bindgen_futures::spawn_local(async move {
            if let Some(win) = web_sys::window() {
                let _ = wasm_bindgen_futures::JsFuture::from(
                    win.navigator().clipboard().write_text(&text),
                )
                .await;
            }
        });
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        if let Ok(mut guard) = native_clipboard_buf().lock() {
            *guard = text.clone();
        }
        #[cfg(target_os = "windows")]
        {
            use std::io::Write;
            if let Ok(mut child) = std::process::Command::new("clip")
                .stdin(std::process::Stdio::piped())
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .spawn()
            {
                if let Some(mut stdin) = child.stdin.take() {
                    let _ = stdin.write_all(text.as_bytes());
                }
                let _ = child.wait();
            }
        }
    }
}

/// Read text from the native clipboard buffer (or OS clipboard on Windows).
#[cfg(not(target_arch = "wasm32"))]
pub fn read_native_clipboard() -> Option<String> {
    if let Ok(guard) = native_clipboard_buf().lock() {
        if !guard.trim().is_empty() {
            return Some(guard.clone());
        }
    }
    #[cfg(target_os = "windows")]
    {
        if let Ok(out) = std::process::Command::new("powershell")
            .args(["-NoProfile", "-Command", "Get-Clipboard -Raw"])
            .output()
        {
            if out.status.success() {
                let s = String::from_utf8_lossy(&out.stdout).into_owned();
                if !s.trim().is_empty() {
                    return Some(s);
                }
            }
        }
    }
    None
}

/// Prompt the operator for a text value (`window.prompt` on wasm32).
pub fn prompt_text(message: &str) -> Option<String> {
    #[cfg(target_arch = "wasm32")]
    {
        web_sys::window()
            .and_then(|w| w.prompt_with_message(message).ok().flatten())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = message;
        None
    }
}

#[cfg(target_arch = "wasm32")]
fn storage() -> Option<web_sys::Storage> {
    web_sys::window().and_then(|w| w.local_storage().ok().flatten())
}

/// Write a persistent key (`localStorage` on wasm32, `~/.webizen/poet/storage/` on native).
pub fn storage_set(key: &str, value: &str) -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        storage()
            .map(|s| s.set_item(key, value).is_ok())
            .unwrap_or(false)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let path = native_storage_path(key);
        if let Some(parent) = path.parent() {
            if std::fs::create_dir_all(parent).is_err() {
                return false;
            }
        }
        std::fs::write(&path, value.as_bytes()).is_ok()
    }
}

/// Read a persistent key (`localStorage` on wasm32, `~/.webizen/poet/storage/` on native).
pub fn storage_get(key: &str) -> Option<String> {
    #[cfg(target_arch = "wasm32")]
    {
        storage().and_then(|s| s.get_item(key).ok().flatten())
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::fs::read_to_string(native_storage_path(key)).ok()
    }
}

/// Open a native OS file picker dialog (returns `None` if cancelled or on wasm32).
pub fn pick_open_file(title: &str, filter: &str) -> Option<String> {
    #[cfg(all(not(target_arch = "wasm32"), target_os = "windows"))]
    {
        let script = format!(
            "Add-Type -AssemblyName System.Windows.Forms; $d = New-Object System.Windows.Forms.OpenFileDialog; $d.Title = '{}'; $d.Filter = '{}'; if ($d.ShowDialog() -eq 'OK') {{ Write-Output $d.FileName }}",
            title.replace('\'', "''"),
            filter.replace('\'', "''")
        );
        let out = std::process::Command::new("powershell")
            .args(["-NoProfile", "-STA", "-Command", &script])
            .output()
            .ok()?;
        if out.status.success() {
            let path = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !path.is_empty() {
                return Some(path);
            }
        }
        None
    }
    #[cfg(not(all(not(target_arch = "wasm32"), target_os = "windows")))]
    {
        let _ = (title, filter);
        None
    }
}

/// Open a native OS Save-As file picker dialog (returns `None` if cancelled or on wasm32).
pub fn pick_save_file(title: &str, filter: &str, default_name: &str) -> Option<String> {
    #[cfg(all(not(target_arch = "wasm32"), target_os = "windows"))]
    {
        let script = format!(
            "Add-Type -AssemblyName System.Windows.Forms; $d = New-Object System.Windows.Forms.SaveFileDialog; $d.Title = '{}'; $d.Filter = '{}'; $d.FileName = '{}'; if ($d.ShowDialog() -eq 'OK') {{ Write-Output $d.FileName }}",
            title.replace('\'', "''"),
            filter.replace('\'', "''"),
            default_name.replace('\'', "''")
        );
        let out = std::process::Command::new("powershell")
            .args(["-NoProfile", "-STA", "-Command", &script])
            .output()
            .ok()?;
        if out.status.success() {
            let path = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !path.is_empty() {
                return Some(path);
            }
        }
        None
    }
    #[cfg(not(all(not(target_arch = "wasm32"), target_os = "windows")))]
    {
        let _ = (title, filter, default_name);
        None
    }
}

/// Export a UTF-8 file to `~/.webizen/poet/exports/<filename>` on native (or clipboard on wasm32).
pub fn export_text_file(filename: &str, contents: &str) -> Result<String, String> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let dir = native_poet_data_dir().join("exports");
        std::fs::create_dir_all(&dir).map_err(|e| format!("Export dir error: {e}"))?;
        let path = dir.join(filename);
        std::fs::write(&path, contents.as_bytes())
            .map_err(|e| format!("Write failed for {}: {e}", path.display()))?;
        Ok(path.display().to_string())
    }
    #[cfg(target_arch = "wasm32")]
    {
        copy_to_clipboard(contents.to_string());
        Ok(format!("clipboard ({filename})"))
    }
}

fn checkpoint_key(w: &Workbench) -> String {
    format!("poet:desk:{}", w.active.id())
}

/// Persist the desk checkpoint (`localStorage` on wasm32, `~/.webizen/poet/storage/` on native).
pub fn save_checkpoint(mut wb: Signal<Workbench>) {
    let mut s = wb();
    if storage_set(&checkpoint_key(&s), &s.to_hcf_json()) {
        s.note("Desk checkpoint saved");
    } else {
        s.note("Checkpoint save failed — storage unavailable");
    }
    s.menu = None;
    wb.set(s);
}

/// Restore the desk from its saved checkpoint.
pub fn load_checkpoint(mut wb: Signal<Workbench>) {
    let mut s = wb();
    match storage_get(&checkpoint_key(&s)) {
        Some(json) if s.restore_hcf_json(&json) => s.note("Desk checkpoint loaded"),
        Some(_) => s.note("Checkpoint payload not recognised"),
        None => s.note("No checkpoint saved for this manifold"),
    }
    s.menu = None;
    wb.set(s);
}

/// Open a `.hcf` desk document from the clipboard (replaces the desk).
pub fn open_hcf_from_clipboard(mut wb: Signal<Workbench>) {
    let mut s = wb();
    s.menu = None;
    wb.set(s);
    #[cfg(target_arch = "wasm32")]
    wasm_bindgen_futures::spawn_local(async move {
        let text = match web_sys::window() {
            Some(win) => {
                wasm_bindgen_futures::JsFuture::from(win.navigator().clipboard().read_text())
                    .await
                    .ok()
                    .and_then(|js| js.as_string())
            }
            None => None,
        };
        let mut s = wb();
        match text {
            Some(t) if s.restore_hcf_json(&t) => s.note("Opened .hcf desk from clipboard"),
            Some(_) => s.note("Clipboard isn't a webizen.hcf/1 document"),
            None => s.note("Clipboard read held — permission denied or empty"),
        }
        wb.set(s);
    });
    #[cfg(not(target_arch = "wasm32"))]
    {
        let mut s = wb();
        match read_native_clipboard() {
            Some(t) if s.restore_hcf_json(&t) => s.note("Opened .hcf desk from OS clipboard"),
            Some(_) => s.note("Clipboard does not contain a valid webizen.hcf/1 JSON document"),
            None => s.note("Clipboard is empty — copy a .hcf JSON desk first"),
        }
        wb.set(s);
    }
}
