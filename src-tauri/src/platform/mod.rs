//! OS abstraction. The Windows Registry exists only on Windows; Linux and macOS
//! get [`crate::editor::Unsupported`], which returns `UNSUPPORTED:` errors that
//! the UI shows as N/A. Nothing is simulated in the desktop build.

#[cfg(windows)]
mod windows;

#[cfg(windows)]
pub use self::windows::{relaunch_elevated, WinRegistry as Registry};

#[cfg(not(windows))]
pub use crate::editor::Unsupported as Registry;

/// `true` when this build talks to a real Windows Registry.
pub const REGISTRY_AVAILABLE: bool = cfg!(windows);

/// Restart the app with administrator rights. Returns `Ok(())` once the elevated
/// instance was started (the caller then exits); an error if the user declined.
#[cfg(not(windows))]
pub fn relaunch_elevated() -> Result<(), String> {
    Err("UNSUPPORTED: elevation is only used for the Windows Registry; there is nothing to elevate on this platform.".into())
}

/// Host name for the sidebar.
pub fn hostname() -> String {
    #[cfg(windows)]
    {
        std::env::var("COMPUTERNAME").unwrap_or_default()
    }
    #[cfg(unix)]
    {
        let mut buf = [0u8; 256];
        // SAFETY: the buffer is valid for `buf.len()` bytes; gethostname NUL-terminates on success.
        let ok = unsafe { libc::gethostname(buf.as_mut_ptr() as *mut libc::c_char, buf.len()) } == 0;
        if !ok {
            return String::new();
        }
        let end = buf.iter().position(|&b| b == 0).unwrap_or(buf.len());
        String::from_utf8_lossy(&buf[..end]).into_owned()
    }
}

/// Short OS label, e.g. "windows x86_64".
pub fn os_label() -> String {
    format!("{} {}", crate::PLATFORM, std::env::consts::ARCH)
}
