//! Shared state, data directory and cross-platform helpers for Logbook Registry Editor.

pub mod gvariant;
pub mod model;
pub mod paths;
pub mod regfile;
pub mod safety;

use std::path::PathBuf;

/// Stable platform identifier used by the UI and the reports.
pub const PLATFORM: &str = if cfg!(windows) {
    "windows"
} else if cfg!(target_os = "macos") {
    "macos"
} else {
    "linux"
};

/// Data folder of the app (backups, audit log, reports).
#[derive(Default)]
pub struct LogbookState {
    pub data: PathBuf,
}

pub fn data_dir() -> PathBuf {
    let base = std::env::var_os(if cfg!(windows) { "APPDATA" } else { "HOME" }).map(PathBuf::from).unwrap_or_default();
    base.join("LogbookRegistryEditor")
}

/// Is the current process running elevated (Windows: token, Unix: euid 0)?
pub fn is_elevated() -> bool {
    #[cfg(windows)]
    {
        unsafe {
            use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE};
            use windows_sys::Win32::Security::{GetTokenInformation, TokenElevation, TOKEN_ELEVATION, TOKEN_QUERY};
            use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

            struct Handle(HANDLE);
            impl Drop for Handle {
                fn drop(&mut self) {
                    if !self.0.is_null() && self.0 != INVALID_HANDLE_VALUE {
                        unsafe { CloseHandle(self.0) };
                    }
                }
            }

            let mut token: HANDLE = std::ptr::null_mut();
            if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 {
                return false;
            }
            let token = Handle(token);
            let mut elev = TOKEN_ELEVATION { TokenIsElevated: 0 };
            let mut ret: u32 = 0;
            let ok = GetTokenInformation(
                token.0,
                TokenElevation,
                &mut elev as *mut TOKEN_ELEVATION as *mut core::ffi::c_void,
                std::mem::size_of::<TOKEN_ELEVATION>() as u32,
                &mut ret,
            );
            ok != 0 && elev.TokenIsElevated != 0
        }
    }
    #[cfg(not(windows))]
    {
        unsafe { libc::geteuid() == 0 }
    }
}

/// Folder where exported reports are written.
pub fn downloads_dir() -> PathBuf {
    let home = std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let d = home.join("Downloads");
    if d.is_dir() { d } else { home }
}

/// Keep only characters that are safe in a file name.
pub fn safe_file_name(name: &str, max: usize) -> String {
    let s: String = name
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_') { c } else { '_' })
        .collect();
    let s = s.trim_matches(|c| c == '.' || c == '_').to_string();
    let s: String = s.chars().take(max).collect();
    if s.is_empty() { "unnamed".into() } else { s }
}
