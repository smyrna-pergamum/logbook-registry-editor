//! Windows registry path handling: hive aliases, protected areas, privilege needs.
//! Pure string logic, compiled and tested on every OS.

pub const HIVES: [(&str, &str); 5] = [
    ("HKEY_CLASSES_ROOT", "HKCR"),
    ("HKEY_CURRENT_USER", "HKCU"),
    ("HKEY_LOCAL_MACHINE", "HKLM"),
    ("HKEY_USERS", "HKU"),
    ("HKEY_CURRENT_CONFIG", "HKCC"),
];

/// Hive paths that can never be written, created, renamed or deleted from Logbook.
pub const BLOCKED: [&str; 3] = ["HKEY_LOCAL_MACHINE\\SAM", "HKEY_LOCAL_MACHINE\\SECURITY", "HKEY_LOCAL_MACHINE\\BCD00000000"];

/// Normalise a user-typed path to `HKEY_…\sub\key` (no trailing backslash).
/// Accepts short aliases (HKLM), a `Computer\` prefix and forward slashes.
pub fn canonical(path: &str) -> Result<String, String> {
    let mut p = path.trim().replace('/', "\\");
    for prefix in ["Computer\\", "COMPUTER\\", "computer\\"] {
        if let Some(rest) = p.strip_prefix(prefix) {
            p = rest.to_string();
        }
    }
    let p = p.trim_matches('\\');
    if p.is_empty() {
        return Err("Empty registry path".into());
    }
    let (root, rest) = match p.find('\\') {
        Some(i) => (&p[..i], &p[i + 1..]),
        None => (p, ""),
    };
    let full = HIVES
        .iter()
        .find(|(f, s)| f.eq_ignore_ascii_case(root) || s.eq_ignore_ascii_case(root))
        .map(|(f, _)| *f)
        .ok_or_else(|| format!("Unknown hive “{root}”. Use HKCR, HKCU, HKLM, HKU or HKCC."))?;
    let parts: Vec<&str> = rest.split('\\').filter(|s| !s.is_empty()).collect();
    if parts.iter().any(|s| s.len() > 255) {
        return Err("A key name in the path is longer than 255 characters".into());
    }
    Ok(if parts.is_empty() { full.to_string() } else { format!("{full}\\{}", parts.join("\\")) })
}

/// Split a canonical path into (hive, subkey).
pub fn split(canon: &str) -> (&str, &str) {
    match canon.find('\\') {
        Some(i) => (&canon[..i], &canon[i + 1..]),
        None => (canon, ""),
    }
}

pub fn parent(canon: &str) -> Option<String> {
    canon.rfind('\\').map(|i| canon[..i].to_string())
}

pub fn leaf(canon: &str) -> &str {
    canon.rsplit('\\').next().unwrap_or(canon)
}

/// Is this path inside SAM, SECURITY or BCD?
pub fn is_blocked(canon: &str) -> bool {
    BLOCKED.iter().any(|b| under(canon, b))
}

/// Areas where a wrong value can stop Windows from booting, signing in or
/// enforcing security policy. Writes here need an explicit extra confirmation.
pub const CRITICAL: [&str; 6] = [
    "HKEY_LOCAL_MACHINE\\SYSTEM",
    "HKEY_LOCAL_MACHINE\\SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\Winlogon",
    "HKEY_LOCAL_MACHINE\\SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\Image File Execution Options",
    "HKEY_LOCAL_MACHINE\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Policies",
    "HKEY_LOCAL_MACHINE\\SOFTWARE\\Policies",
    "HKEY_LOCAL_MACHINE\\SOFTWARE\\Microsoft\\Windows Defender",
];

fn under(canon: &str, base: &str) -> bool {
    let up = canon.to_ascii_uppercase();
    let b = base.to_ascii_uppercase();
    up == b || up.starts_with(&format!("{b}\\"))
}

/// Is this path inside a system-critical area (see [`CRITICAL`])?
pub fn is_critical(canon: &str) -> bool {
    CRITICAL.iter().any(|b| under(canon, b))
}

/// Writes outside HKEY_CURRENT_USER need an elevated process.
pub fn needs_admin(canon: &str) -> bool {
    !split(canon).0.eq_ignore_ascii_case("HKEY_CURRENT_USER")
}

/// Refuse writes to protected areas and to a bare hive root.
pub fn check_writable(canon: &str, elevated: bool) -> Result<(), String> {
    if is_blocked(canon) {
        return Err(format!("{canon} is protected: SAM, SECURITY and BCD are read-only by policy"));
    }
    if needs_admin(canon) && !elevated {
        return Err("ELEVATION_REQUIRED: changes outside HKEY_CURRENT_USER need administrator rights".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aliases_and_prefixes_normalise() {
        assert_eq!(canonical("HKLM\\Software\\").unwrap(), "HKEY_LOCAL_MACHINE\\Software");
        assert_eq!(canonical("hkcu/Software//X").unwrap(), "HKEY_CURRENT_USER\\Software\\X");
        assert_eq!(canonical("Computer\\HKEY_USERS").unwrap(), "HKEY_USERS");
        assert!(canonical("HKXX\\a").is_err());
        assert!(canonical("  ").is_err());
    }

    #[test]
    fn protected_hives() {
        for p in ["HKEY_LOCAL_MACHINE\\SAM", "HKEY_LOCAL_MACHINE\\sam\\Domains", "HKEY_LOCAL_MACHINE\\SECURITY\\Policy", "HKEY_LOCAL_MACHINE\\BCD00000000"] {
            assert!(is_blocked(p), "{p}");
            assert!(check_writable(p, true).is_err());
        }
        assert!(!is_blocked("HKEY_LOCAL_MACHINE\\SAMPLE"));
        assert!(!is_blocked("HKEY_LOCAL_MACHINE\\SOFTWARE"));
    }

    #[test]
    fn critical_areas() {
        assert!(is_critical("HKEY_LOCAL_MACHINE\\SYSTEM"));
        assert!(is_critical("HKEY_LOCAL_MACHINE\\system\\CurrentControlSet\\Services"));
        assert!(is_critical("HKEY_LOCAL_MACHINE\\SOFTWARE\\Policies\\Microsoft"));
        assert!(!is_critical("HKEY_LOCAL_MACHINE\\SYSTEMX"));
        assert!(!is_critical("HKEY_CURRENT_USER\\Software\\Policies"));
    }

    #[test]
    fn admin_rules() {
        assert!(check_writable("HKEY_CURRENT_USER\\Software\\X", false).is_ok());
        let e = check_writable("HKEY_LOCAL_MACHINE\\SOFTWARE\\X", false).unwrap_err();
        assert!(e.starts_with("ELEVATION_REQUIRED"));
        assert!(check_writable("HKEY_LOCAL_MACHINE\\SOFTWARE\\X", true).is_ok());
    }

    #[test]
    fn split_parent_leaf() {
        assert_eq!(split("HKEY_CURRENT_USER\\a\\b"), ("HKEY_CURRENT_USER", "a\\b"));
        assert_eq!(split("HKEY_USERS"), ("HKEY_USERS", ""));
        assert_eq!(parent("HKEY_CURRENT_USER\\a\\b").unwrap(), "HKEY_CURRENT_USER\\a");
        assert_eq!(leaf("HKEY_CURRENT_USER\\a\\b"), "b");
    }
}
