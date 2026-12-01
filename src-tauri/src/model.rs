//! Typed registry values shared by every backend and the `.reg` codec.
//!
//! The UI always edits values as text. [`parse_input`] turns that text into a
//! typed [`RegData`] and rejects anything that does not fit the type, so a bad
//! value never reaches the registry.

use serde_json::{json, Value};

/// A Windows registry value. dconf and plist values reuse the string forms.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RegData {
    Sz(String),
    ExpandSz(String),
    MultiSz(Vec<String>),
    Dword(u32),
    Qword(u64),
    Binary(Vec<u8>),
    /// Any other raw type (REG_NONE = 0, REG_LINK, resource lists...).
    Raw(u32, Vec<u8>),
}

pub const REG_NONE: u32 = 0;
pub const REG_SZ: u32 = 1;
pub const REG_EXPAND_SZ: u32 = 2;
pub const REG_BINARY: u32 = 3;
pub const REG_DWORD: u32 = 4;
pub const REG_MULTI_SZ: u32 = 7;
pub const REG_QWORD: u32 = 11;

/// Kinds the editor can create on Windows, in menu order.
pub const WINDOWS_KINDS: [&str; 6] = ["REG_SZ", "REG_EXPAND_SZ", "REG_MULTI_SZ", "REG_DWORD", "REG_QWORD", "REG_BINARY"];

/// Largest value the editor accepts (the registry allows ~1 MB per value).
pub const MAX_VALUE_BYTES: usize = 1024 * 1024;

impl RegData {
    pub fn type_id(&self) -> u32 {
        match self {
            RegData::Sz(_) => REG_SZ,
            RegData::ExpandSz(_) => REG_EXPAND_SZ,
            RegData::MultiSz(_) => REG_MULTI_SZ,
            RegData::Dword(_) => REG_DWORD,
            RegData::Qword(_) => REG_QWORD,
            RegData::Binary(_) => REG_BINARY,
            RegData::Raw(t, _) => *t,
        }
    }

    pub fn kind(&self) -> String {
        kind_name(self.type_id())
    }

    /// Raw little-endian bytes as stored by the registry.
    pub fn to_bytes(&self) -> Vec<u8> {
        match self {
            RegData::Sz(s) | RegData::ExpandSz(s) => utf16z(s),
            RegData::MultiSz(v) => {
                let mut out = Vec::new();
                for s in v {
                    out.extend(utf16z(s));
                }
                out.extend([0, 0]);
                out
            }
            RegData::Dword(n) => n.to_le_bytes().to_vec(),
            RegData::Qword(n) => n.to_le_bytes().to_vec(),
            RegData::Binary(b) | RegData::Raw(_, b) => b.clone(),
        }
    }

    /// Decode raw registry bytes. Malformed strings fall back to `Raw` so data is never lost.
    pub fn from_bytes(vtype: u32, b: &[u8]) -> RegData {
        match vtype {
            REG_SZ => RegData::Sz(from_utf16z(b)),
            REG_EXPAND_SZ => RegData::ExpandSz(from_utf16z(b)),
            REG_MULTI_SZ => RegData::MultiSz(split_multi(b)),
            REG_DWORD if b.len() == 4 => RegData::Dword(u32::from_le_bytes([b[0], b[1], b[2], b[3]])),
            REG_QWORD if b.len() == 8 => RegData::Qword(u64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]])),
            REG_BINARY => RegData::Binary(b.to_vec()),
            t => RegData::Raw(t, b.to_vec()),
        }
    }

    /// The text the editor shows in its input box. [`parse_input`] reverses it.
    pub fn edit_text(&self) -> String {
        match self {
            RegData::Sz(s) | RegData::ExpandSz(s) => s.clone(),
            RegData::MultiSz(v) => v.join("\n"),
            RegData::Dword(n) => n.to_string(),
            RegData::Qword(n) => n.to_string(),
            RegData::Binary(b) | RegData::Raw(_, b) => hex_spaced(b),
        }
    }

    /// One-line summary for the values table (regedit style).
    pub fn display(&self) -> String {
        match self {
            RegData::Sz(s) | RegData::ExpandSz(s) => s.clone(),
            RegData::MultiSz(v) => v.join(" · "),
            RegData::Dword(n) => format!("0x{n:08x} ({n})"),
            RegData::Qword(n) => format!("0x{n:016x} ({n})"),
            RegData::Binary(b) | RegData::Raw(_, b) => {
                if b.is_empty() {
                    "(zero-length binary value)".into()
                } else if b.len() > 64 {
                    format!("{} … ({} bytes)", hex_spaced(&b[..64]), b.len())
                } else {
                    hex_spaced(b)
                }
            }
        }
    }

    pub fn to_json(&self, name: &str) -> Value {
        json!({
            "name": name,
            "kind": self.kind(),
            "data": self.edit_text(),
            "display": self.display(),
            "size": self.to_bytes().len(),
            "binary": matches!(self, RegData::Binary(_) | RegData::Raw(..)),
        })
    }
}

pub fn kind_name(t: u32) -> String {
    match t {
        REG_NONE => "REG_NONE".into(),
        REG_SZ => "REG_SZ".into(),
        REG_EXPAND_SZ => "REG_EXPAND_SZ".into(),
        REG_BINARY => "REG_BINARY".into(),
        REG_DWORD => "REG_DWORD".into(),
        5 => "REG_DWORD_BIG_ENDIAN".into(),
        6 => "REG_LINK".into(),
        REG_MULTI_SZ => "REG_MULTI_SZ".into(),
        8 => "REG_RESOURCE_LIST".into(),
        9 => "REG_FULL_RESOURCE_DESCRIPTOR".into(),
        10 => "REG_RESOURCE_REQUIREMENTS_LIST".into(),
        REG_QWORD => "REG_QWORD".into(),
        t => format!("REG_0x{t:x}"),
    }
}

/// Parse editor text for a value of `kind`. This is the single validation point for writes.
pub fn parse_input(kind: &str, text: &str) -> Result<RegData, String> {
    let d = match kind.trim().to_ascii_uppercase().as_str() {
        "REG_SZ" => RegData::Sz(check_str(text)?),
        "REG_EXPAND_SZ" => RegData::ExpandSz(check_str(text)?),
        "REG_MULTI_SZ" => {
            let norm = text.replace("\r\n", "\n");
            let mut lines: Vec<String> = norm.split('\n').map(str::to_string).collect();
            while lines.last().map(|l| l.is_empty()).unwrap_or(false) {
                lines.pop();
            }
            if lines.iter().any(|l| l.is_empty()) {
                return Err("REG_MULTI_SZ cannot contain empty lines (an empty string ends the list)".into());
            }
            for l in &lines {
                check_str(l)?;
            }
            RegData::MultiSz(lines)
        }
        "REG_DWORD" => RegData::Dword(parse_uint(text, u32::MAX as u64)? as u32),
        "REG_QWORD" => RegData::Qword(parse_uint(text, u64::MAX)?),
        "REG_BINARY" => RegData::Binary(parse_hex(text)?),
        "REG_NONE" => RegData::Raw(REG_NONE, parse_hex(text)?),
        other => return Err(format!("Unsupported value type: {other}")),
    };
    if d.to_bytes().len() > MAX_VALUE_BYTES {
        return Err("Value is larger than 1 MB".into());
    }
    Ok(d)
}

fn check_str(s: &str) -> Result<String, String> {
    if s.contains('\0') {
        return Err("Text values cannot contain NUL characters".into());
    }
    Ok(s.to_string())
}

/// Decimal or `0x` hexadecimal, no sign, within `max`.
pub fn parse_uint(text: &str, max: u64) -> Result<u64, String> {
    let t = text.trim().replace('_', "");
    if t.is_empty() {
        return Err("Enter a number".into());
    }
    let v = if let Some(h) = t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")) {
        u64::from_str_radix(h, 16).map_err(|_| format!("“{text}” is not a valid hexadecimal number"))?
    } else {
        t.parse::<u64>().map_err(|_| format!("“{text}” is not a valid unsigned number"))?
    };
    if v > max {
        return Err(format!("{v} is too large (maximum {max})"));
    }
    Ok(v)
}

/// Hex bytes separated by spaces, commas, colons or newlines; `0x` prefixes allowed.
pub fn parse_hex(text: &str) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    for tok in text.split(|c: char| c.is_whitespace() || c == ',' || c == ':' || c == '-').filter(|t| !t.is_empty()) {
        let tok = tok.strip_prefix("0x").or_else(|| tok.strip_prefix("0X")).unwrap_or(tok);
        if tok.len() % 2 != 0 {
            return Err(format!("“{tok}” is not a whole number of hex bytes"));
        }
        for i in (0..tok.len()).step_by(2) {
            let byte = u8::from_str_radix(&tok[i..i + 2], 16).map_err(|_| format!("“{tok}” is not hexadecimal"))?;
            out.push(byte);
        }
    }
    Ok(out)
}

pub fn hex_spaced(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect::<Vec<_>>().join(" ")
}

pub fn utf16z(s: &str) -> Vec<u8> {
    let mut v: Vec<u8> = s.encode_utf16().flat_map(|u| u.to_le_bytes()).collect();
    v.extend([0, 0]);
    v
}

fn utf16_units(b: &[u8]) -> Vec<u16> {
    b.as_chunks::<2>()
        .0
        .iter()
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .collect()
}

pub fn from_utf16z(b: &[u8]) -> String {
    let u = utf16_units(b);
    let end = u.iter().position(|&c| c == 0).unwrap_or(u.len());
    String::from_utf16_lossy(&u[..end])
}

pub fn split_multi(b: &[u8]) -> Vec<String> {
    let u = utf16_units(b);
    let mut out = Vec::new();
    for part in u.split(|&c| c == 0) {
        if part.is_empty() {
            // Two NULs in a row end the list.
            break;
        }
        out.push(String::from_utf16_lossy(part));
    }
    out
}

/// Value names: any text without NUL, at most 16 383 characters (Windows limit).
pub fn check_value_name(name: &str) -> Result<(), String> {
    if name.contains('\0') {
        return Err("Value names cannot contain NUL".into());
    }
    if name.chars().count() > 16_383 {
        return Err("Value name is too long".into());
    }
    Ok(())
}

/// Key names: 1–255 characters, no backslash, no NUL.
pub fn check_key_name(name: &str) -> Result<(), String> {
    if name.is_empty() || name.trim().is_empty() {
        return Err("Key name cannot be empty".into());
    }
    if name.contains('\\') || name.contains('\0') {
        return Err("Key names cannot contain a backslash".into());
    }
    if name.chars().count() > 255 {
        return Err("Key name is longer than 255 characters".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dword_accepts_decimal_and_hex_and_rejects_overflow() {
        assert_eq!(parse_input("REG_DWORD", "10").unwrap(), RegData::Dword(10));
        assert_eq!(parse_input("reg_dword", " 0xFFFFFFFF ").unwrap(), RegData::Dword(u32::MAX));
        assert!(parse_input("REG_DWORD", "4294967296").is_err());
        assert!(parse_input("REG_DWORD", "-1").is_err());
        assert!(parse_input("REG_DWORD", "").is_err());
        assert!(parse_input("REG_DWORD", "12abc").is_err());
    }

    #[test]
    fn qword_full_range() {
        assert_eq!(parse_input("REG_QWORD", "0xffffffffffffffff").unwrap(), RegData::Qword(u64::MAX));
        assert_eq!(parse_input("REG_QWORD", "18446744073709551615").unwrap(), RegData::Qword(u64::MAX));
        assert!(parse_input("REG_QWORD", "18446744073709551616").is_err());
    }

    #[test]
    fn binary_hex_formats() {
        assert_eq!(parse_input("REG_BINARY", "01 02,0a:FF\n0x10").unwrap(), RegData::Binary(vec![1, 2, 10, 255, 16]));
        assert_eq!(parse_input("REG_BINARY", "0102ff").unwrap(), RegData::Binary(vec![1, 2, 255]));
        assert_eq!(parse_input("REG_BINARY", "").unwrap(), RegData::Binary(vec![]));
        assert!(parse_input("REG_BINARY", "0g").is_err());
        assert!(parse_input("REG_BINARY", "123").is_err());
    }

    #[test]
    fn multi_sz_rules() {
        assert_eq!(parse_input("REG_MULTI_SZ", "a\r\nb\n").unwrap(), RegData::MultiSz(vec!["a".into(), "b".into()]));
        assert!(parse_input("REG_MULTI_SZ", "a\n\nb").is_err());
        assert_eq!(parse_input("REG_MULTI_SZ", "").unwrap(), RegData::MultiSz(vec![]));
    }

    #[test]
    fn strings_reject_nul_and_unknown_types() {
        assert!(parse_input("REG_SZ", "a\0b").is_err());
        assert!(parse_input("REG_FOO", "x").is_err());
        assert!(parse_input("REG_SZ", &"x".repeat(600_000)).is_err());
    }

    #[test]
    fn byte_round_trip_for_every_kind() {
        let all = [
            RegData::Sz("Grüße ⚓".into()),
            RegData::ExpandSz("%SystemRoot%\\x".into()),
            RegData::MultiSz(vec!["one".into(), "two".into()]),
            RegData::MultiSz(vec![]),
            RegData::Dword(0xdeadbeef),
            RegData::Qword(1 << 40),
            RegData::Binary(vec![0, 1, 2, 255]),
            RegData::Raw(0, vec![]),
        ];
        for d in all {
            assert_eq!(RegData::from_bytes(d.type_id(), &d.to_bytes()), d);
            assert_eq!(parse_input(&d.kind(), &d.edit_text()).unwrap(), d, "edit text round trip for {:?}", d);
        }
    }

    #[test]
    fn malformed_dword_is_kept_raw() {
        assert_eq!(RegData::from_bytes(REG_DWORD, &[1, 2]), RegData::Raw(REG_DWORD, vec![1, 2]));
    }

    #[test]
    fn names_are_validated() {
        assert!(check_key_name("Run").is_ok());
        assert!(check_key_name("").is_err());
        assert!(check_key_name("a\\b").is_err());
        assert!(check_key_name(&"k".repeat(256)).is_err());
        assert!(check_value_name("").is_ok());
        assert!(check_value_name("a\0").is_err());
    }

    #[test]
    fn display_is_regedit_like() {
        assert_eq!(RegData::Dword(10).display(), "0x0000000a (10)");
        assert_eq!(RegData::Binary(vec![]).display(), "(zero-length binary value)");
    }
}
