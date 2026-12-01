//! `.reg` file codec (regedit "Version 5.00" and legacy REGEDIT4).
//!
//! Used for offline viewing on every OS, for imports, and for the backups
//! Logbook writes before each Windows registry change.

use crate::model::{self, RegData};
use crate::paths;
use serde_json::{json, Value};

pub const HEADER: &str = "Windows Registry Editor Version 5.00";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeyOp {
    /// `[-HKEY_…\path]`: delete the key and its subtree.
    DeleteKey(String),
    /// `[HKEY_…\path]` followed by value lines; `None` data means `"name"=-` (delete).
    Key { path: String, values: Vec<(String, Option<RegData>)> },
}

#[derive(Debug, Default)]
pub struct RegFile {
    pub legacy: bool,
    pub ops: Vec<KeyOp>,
    /// (1-based line number, message). Bad lines are skipped, the rest still loads.
    pub errors: Vec<(usize, String)>,
}

/// Decode file bytes: UTF-16LE (regedit default, with BOM), UTF-8 with or without BOM.
pub fn decode(bytes: &[u8]) -> String {
    if bytes.starts_with(&[0xFF, 0xFE]) {
        let u: Vec<u16> = bytes[2..]
            .as_chunks::<2>()
            .0
            .iter()
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        return String::from_utf16_lossy(&u);
    }
    let b = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes);
    String::from_utf8_lossy(b).into_owned()
}

/// Encode as regedit does: UTF-16LE with a BOM.
pub fn encode_utf16(text: &str) -> Vec<u8> {
    let mut out = vec![0xFF, 0xFE];
    out.extend(text.encode_utf16().flat_map(|u| u.to_le_bytes()));
    out
}

pub fn parse(text: &str) -> Result<RegFile, String> {
    let text = text.trim_start_matches('\u{feff}');
    let mut lines = text.lines().enumerate().peekable();
    // Header: first non-empty line.
    let mut out = RegFile::default();
    loop {
        match lines.next() {
            Some((_, l)) if l.trim().is_empty() => continue,
            Some((_, l)) => {
                let h = l.trim();
                if h == HEADER {
                    break;
                }
                if h.eq_ignore_ascii_case("REGEDIT4") {
                    out.legacy = true;
                    break;
                }
                return Err("Not a registry file: the first line must be “Windows Registry Editor Version 5.00” or “REGEDIT4”".into());
            }
            None => return Err("The file is empty".into()),
        }
    }

    type KeyValues = Vec<(String, Option<RegData>)>;
    type Current = Option<(String, KeyValues)>;
    let mut current: Current = None;
    let flush = |cur: &mut Current, ops: &mut Vec<KeyOp>| {
        if let Some((path, values)) = cur.take() {
            ops.push(KeyOp::Key { path, values });
        }
    };

    while let Some((idx, raw)) = lines.next() {
        let lineno = idx + 1;
        let mut line = raw.trim().to_string();
        if line.is_empty() || line.starts_with(';') {
            continue;
        }
        // Hex data may continue over several lines ending in a backslash.
        while line.ends_with('\\') && is_hex_value(&line) {
            line.pop();
            match lines.next() {
                Some((_, next)) => line.push_str(next.trim()),
                None => break,
            }
        }
        if line.starts_with('[') {
            flush(&mut current, &mut out.ops);
            if !line.ends_with(']') {
                out.errors.push((lineno, "Key line is missing its closing ]".into()));
                continue;
            }
            let inner = &line[1..line.len() - 1];
            let (delete, p) = match inner.strip_prefix('-') {
                Some(rest) => (true, rest),
                None => (false, inner),
            };
            match paths::canonical(p) {
                Ok(c) if delete => out.ops.push(KeyOp::DeleteKey(c)),
                Ok(c) => current = Some((c, Vec::new())),
                Err(e) => out.errors.push((lineno, e)),
            }
            continue;
        }
        let Some((_, values)) = current.as_mut() else {
            out.errors.push((lineno, "Value outside of a [key] section".into()));
            continue;
        };
        match parse_value_line(&line, out.legacy) {
            Ok(v) => values.push(v),
            Err(e) => out.errors.push((lineno, e)),
        }
    }
    flush(&mut current, &mut out.ops);
    Ok(out)
}

fn is_hex_value(line: &str) -> bool {
    // After the name, the data starts with hex: or hex(N):
    match split_name(line) {
        Ok((_, rest)) => rest.trim_start().strip_prefix('=').map(|d| d.trim_start().to_ascii_lowercase().starts_with("hex")).unwrap_or(false),
        Err(_) => false,
    }
}

/// Split `"name"=…` or `@=…` into (name, rest-starting-at-=).
fn split_name(line: &str) -> Result<(String, &str), String> {
    if let Some(rest) = line.strip_prefix('@') {
        return Ok((String::new(), rest));
    }
    if !line.starts_with('"') {
        return Err("Value lines start with \"name\" or @".into());
    }
    let (name, used) = read_quoted(&line[1..])?;
    Ok((name, &line[1 + used..]))
}

/// Read a quoted string body (after the opening quote). Returns (text, bytes consumed incl. closing quote).
fn read_quoted(s: &str) -> Result<(String, usize), String> {
    let mut out = String::new();
    let mut chars = s.char_indices();
    while let Some((i, c)) = chars.next() {
        match c {
            '\\' => match chars.next() {
                Some((_, e)) => out.push(e),
                None => return Err("Unterminated escape".into()),
            },
            '"' => return Ok((out, i + 1)),
            c => out.push(c),
        }
    }
    Err("Missing closing quote".into())
}

fn parse_value_line(line: &str, legacy: bool) -> Result<(String, Option<RegData>), String> {
    let (name, rest) = split_name(line)?;
    let data = rest.trim_start().strip_prefix('=').ok_or("Expected = after the value name")?.trim();
    if data == "-" {
        return Ok((name, None));
    }
    if let Some(s) = data.strip_prefix('"') {
        let (text, used) = read_quoted(s)?;
        if !s[used..].trim().is_empty() {
            return Err("Unexpected text after the closing quote".into());
        }
        return Ok((name, Some(RegData::Sz(text))));
    }
    let lower = data.to_ascii_lowercase();
    if let Some(h) = lower.strip_prefix("dword:") {
        let h = h.trim();
        if h.is_empty() || h.len() > 8 {
            return Err("dword: needs 1–8 hex digits".into());
        }
        let n = u32::from_str_radix(h, 16).map_err(|_| format!("Invalid dword “{h}”"))?;
        return Ok((name, Some(RegData::Dword(n))));
    }
    let (vtype, hex) = if let Some(h) = lower.strip_prefix("hex:") {
        (model::REG_BINARY, h)
    } else if let Some(h) = lower.strip_prefix("hex(") {
        let close = h.find("):").ok_or("Malformed hex(type): prefix")?;
        let t = u32::from_str_radix(&h[..close], 16).map_err(|_| "Malformed hex type number".to_string())?;
        (t, &h[close + 2..])
    } else {
        return Err(format!("Unknown data format “{}”", data.chars().take(24).collect::<String>()));
    };
    let bytes = model::parse_hex(hex)?;
    // REGEDIT4 stores hex(2)/hex(7) strings as 8-bit text; widen them so the type decodes.
    let bytes = if legacy && (vtype == model::REG_EXPAND_SZ || vtype == model::REG_MULTI_SZ) {
        bytes.iter().flat_map(|&b| [b, 0]).collect()
    } else {
        bytes
    };
    Ok((name, Some(RegData::from_bytes(vtype, &bytes))))
}

// ── Export ─────────────────────────────────────────────────────────────

fn quote(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}

fn hex_lines(prefix: String, bytes: &[u8]) -> String {
    let mut out = String::new();
    let mut line = prefix;
    for (i, b) in bytes.iter().enumerate() {
        let piece = if i + 1 < bytes.len() { format!("{b:02x},") } else { format!("{b:02x}") };
        if line.len() + piece.len() > 79 && !line.trim().is_empty() && !line.ends_with(':') {
            out.push_str(&line);
            out.push_str("\\\r\n");
            line = "  ".to_string();
        }
        line.push_str(&piece);
    }
    out.push_str(&line);
    out
}

pub fn value_line(name: &str, d: &RegData) -> String {
    let n = if name.is_empty() { "@".to_string() } else { quote(name) };
    match d {
        RegData::Sz(s) if !s.contains('\n') && !s.contains('\r') => format!("{n}={}", quote(s)),
        RegData::Dword(v) => format!("{n}=dword:{v:08x}"),
        RegData::Binary(b) => hex_lines(format!("{n}=hex:"), b),
        other => hex_lines(format!("{n}=hex({:x}):", other.type_id()), &other.to_bytes()),
    }
}

pub fn deleted_value_line(name: &str) -> String {
    let n = if name.is_empty() { "@".to_string() } else { quote(name) };
    format!("{n}=-")
}

/// Render operations as a Version 5.00 file with CRLF line endings.
pub fn export(ops: &[KeyOp]) -> String {
    let mut out = String::from(HEADER);
    out.push_str("\r\n");
    for op in ops {
        out.push_str("\r\n");
        match op {
            KeyOp::DeleteKey(p) => {
                out.push_str(&format!("[-{p}]\r\n"));
            }
            KeyOp::Key { path, values } => {
                out.push_str(&format!("[{path}]\r\n"));
                for (name, d) in values {
                    let l = match d {
                        Some(d) => value_line(name, d),
                        None => deleted_value_line(name),
                    };
                    out.push_str(&l);
                    out.push_str("\r\n");
                }
            }
        }
    }
    out
}

/// Offline view for the UI: one entry per key, values decoded.
pub fn to_json(f: &RegFile) -> Value {
    let keys: Vec<Value> = f
        .ops
        .iter()
        .map(|op| match op {
            KeyOp::DeleteKey(p) => json!({ "path": p, "deleted": true, "values": [] }),
            KeyOp::Key { path, values } => json!({
                "path": path,
                "deleted": false,
                "values": values.iter().map(|(n, d)| match d {
                    Some(d) => d.to_json(n),
                    None => json!({ "name": n, "kind": "(delete)", "data": "", "display": "Deletes this value on import", "size": 0, "binary": false }),
                }).collect::<Vec<_>>(),
            }),
        })
        .collect();
    json!({
        "legacy": f.legacy,
        "keys": keys,
        "errors": f.errors.iter().map(|(l, m)| json!({ "line": l, "message": m })).collect::<Vec<_>>(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "Windows Registry Editor Version 5.00\r\n\r\n; comment\r\n[HKEY_CURRENT_USER\\Software\\Logbook]\r\n@=\"default\"\r\n\"Path\"=\"C:\\\\Tools\\\\\\\"x\\\"\"\r\n\"Count\"=dword:0000000a\r\n\"Big\"=hex(b):00,00,00,00,00,01,00,00\r\n\"Blob\"=hex:de,ad,\\\r\n  be,ef\r\n\"Env\"=hex(2):25,00,54,00,4d,00,50,00,25,00,00,00\r\n\"List\"=hex(7):61,00,00,00,62,00,00,00,00,00\r\n\"Gone\"=-\r\n\r\n[-HKLM\\Software\\Old]\r\n";

    #[test]
    fn parses_every_value_form() {
        let f = parse(SAMPLE).unwrap();
        assert!(f.errors.is_empty(), "{:?}", f.errors);
        assert_eq!(f.ops.len(), 2);
        let KeyOp::Key { path, values } = &f.ops[0] else { panic!() };
        assert_eq!(path, "HKEY_CURRENT_USER\\Software\\Logbook");
        assert_eq!(values[0], (String::new(), Some(RegData::Sz("default".into()))));
        assert_eq!(values[1], ("Path".into(), Some(RegData::Sz("C:\\Tools\\\"x\"".into()))));
        assert_eq!(values[2].1, Some(RegData::Dword(10)));
        assert_eq!(values[3].1, Some(RegData::Qword(1 << 40)));
        assert_eq!(values[4].1, Some(RegData::Binary(vec![0xde, 0xad, 0xbe, 0xef])));
        assert_eq!(values[5].1, Some(RegData::ExpandSz("%TMP%".into())));
        assert_eq!(values[6].1, Some(RegData::MultiSz(vec!["a".into(), "b".into()])));
        assert_eq!(values[7], ("Gone".into(), None));
        assert_eq!(f.ops[1], KeyOp::DeleteKey("HKEY_LOCAL_MACHINE\\Software\\Old".into()));
    }

    #[test]
    fn export_then_parse_round_trips() {
        let ops = vec![
            KeyOp::Key {
                path: "HKEY_CURRENT_USER\\Software\\Logbook \"quoted\"".into(),
                values: vec![
                    (String::new(), Some(RegData::Sz("x".into()))),
                    ("multi line".into(), Some(RegData::Sz("line1\r\nline2".into()))),
                    ("back\\slash".into(), Some(RegData::Sz("C:\\".into()))),
                    ("dw".into(), Some(RegData::Dword(u32::MAX))),
                    ("qw".into(), Some(RegData::Qword(u64::MAX))),
                    ("bin".into(), Some(RegData::Binary((0..=255).collect()))),
                    ("empty".into(), Some(RegData::Binary(vec![]))),
                    ("none".into(), Some(RegData::Raw(0, vec![1]))),
                    ("ms".into(), Some(RegData::MultiSz(vec!["⚓ anchor".into(), "knot".into()]))),
                    ("del".into(), None),
                ],
            },
            KeyOp::DeleteKey("HKEY_CURRENT_USER\\Software\\Old".into()),
        ];
        let text = export(&ops);
        assert!(text.lines().all(|l| l.len() <= 80), "regedit-style line wrapping");
        let back = parse(&text).unwrap();
        assert!(back.errors.is_empty(), "{:?}", back.errors);
        assert_eq!(back.ops, ops);
    }

    #[test]
    fn utf16_encoding_round_trip() {
        let t = export(&[KeyOp::Key { path: "HKEY_CURRENT_USER\\Ğ".into(), values: vec![("ş".into(), Some(RegData::Sz("ü".into())))] }]);
        let bytes = encode_utf16(&t);
        assert_eq!(&bytes[..2], &[0xFF, 0xFE]);
        assert_eq!(decode(&bytes), t);
        assert_eq!(decode(&[0xEF, 0xBB, 0xBF, b'a']), "a");
    }

    #[test]
    fn legacy_regedit4_strings_are_widened() {
        let f = parse("REGEDIT4\n\n[HKEY_CURRENT_USER\\X]\n\"E\"=hex(2):41,42,00\n").unwrap();
        assert!(f.legacy);
        let KeyOp::Key { values, .. } = &f.ops[0] else { panic!() };
        assert_eq!(values[0].1, Some(RegData::ExpandSz("AB".into())));
    }

    #[test]
    fn bad_lines_are_reported_not_fatal() {
        let f = parse("Windows Registry Editor Version 5.00\n\"orphan\"=\"x\"\n[HKEY_NOPE\\x]\n[HKEY_CURRENT_USER\\ok]\n\"a\"=dword:xyz\n\"b\"=\"fine\"\n\"c\"=weird:1\n\"d\"=\"unterminated\n").unwrap();
        assert_eq!(f.errors.len(), 5, "{:?}", f.errors);
        let KeyOp::Key { values, .. } = &f.ops[0] else { panic!() };
        assert_eq!(values.len(), 1);
        assert!(f.errors.iter().any(|(l, _)| *l == 2));
    }

    #[test]
    fn rejects_non_registry_files() {
        assert!(parse("hello").is_err());
        assert!(parse("").is_err());
    }

    #[test]
    fn json_view_marks_deletions() {
        let f = parse(SAMPLE).unwrap();
        let j = to_json(&f);
        assert_eq!(j["keys"][1]["deleted"], true);
        assert_eq!(j["keys"][0]["values"][2]["kind"], "REG_DWORD");
        assert_eq!(j["keys"][0]["values"][7]["kind"], "(delete)");
    }
}
