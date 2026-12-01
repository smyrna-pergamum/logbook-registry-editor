//! GNOME dconf / GSettings helpers: GVariant text values, `dconf dump` key files,
//! `gsettings list-recursively` lines and dotted schema trees. Pure text logic,
//! tested on every OS; the Linux backend runs the actual commands.

use serde_json::{json, Value};

/// Kinds the editor offers for new dconf values.
pub const KINDS: [&str; 7] = ["string", "boolean", "int32", "uint32", "int64", "double", "gvariant"];

/// Best-effort type name for GVariant text, for display only.
pub fn infer_kind(v: &str) -> &'static str {
    let t = v.trim();
    if t == "true" || t == "false" {
        return "boolean";
    }
    if (t.starts_with('\'') && t.ends_with('\'') && t.len() >= 2) || (t.starts_with('"') && t.ends_with('"') && t.len() >= 2) {
        return "string";
    }
    for (p, k) in [("uint32 ", "uint32"), ("int64 ", "int64"), ("uint64 ", "uint64"), ("int16 ", "int16"), ("uint16 ", "uint16"), ("byte ", "byte"), ("objectpath ", "objectpath")] {
        if t.starts_with(p) {
            return k;
        }
    }
    if t.parse::<i64>().is_ok() {
        return "int32";
    }
    if t.parse::<f64>().is_ok() {
        return "double";
    }
    if t.starts_with("@as") || (t.starts_with("['") || t.starts_with("[\"")) {
        return "string[]";
    }
    if t.starts_with('[') || t.starts_with("@a") {
        return "array";
    }
    if t.starts_with('(') {
        return "tuple";
    }
    if t.starts_with('{') {
        return "dict";
    }
    if t.starts_with('<') {
        return "variant";
    }
    "gvariant"
}

/// Quote text as a GVariant string literal.
pub fn quote(s: &str) -> String {
    format!("'{}'", s.replace('\\', "\\\\").replace('\'', "\\'"))
}

/// Reverse of [`quote`] for display and editing. Returns None if `v` is not a simple string literal.
pub fn unquote(v: &str) -> Option<String> {
    let t = v.trim();
    let q = t.chars().next()?;
    if (q != '\'' && q != '"') || t.len() < 2 || !t.ends_with(q) {
        return None;
    }
    let inner = &t[1..t.len() - 1];
    let mut out = String::new();
    let mut it = inner.chars();
    while let Some(c) = it.next() {
        if c == '\\' {
            match it.next()? {
                'n' => out.push('\n'),
                't' => out.push('\t'),
                e => out.push(e),
            }
        } else if c == q {
            return None; // an unescaped quote means this is not a single literal
        } else {
            out.push(c);
        }
    }
    Some(out)
}

/// Value JSON for the UI. Strings are edited without quotes; everything else as GVariant text.
pub fn value_json(name: &str, gv: &str) -> Value {
    let kind = infer_kind(gv);
    let data = if kind == "string" { unquote(gv).unwrap_or_else(|| gv.to_string()) } else { gv.to_string() };
    json!({ "name": name, "kind": kind, "data": data, "display": gv, "size": gv.len(), "binary": false })
}

/// Turn editor text into GVariant text for `kind`, validating simple types.
/// A leading space is added to values that start with `-`, so the CLI never reads them as options.
pub fn parse_input(kind: &str, text: &str) -> Result<String, String> {
    let t = text.trim();
    let gv = match kind {
        "string" => {
            if text.contains('\0') {
                return Err("Strings cannot contain NUL".into());
            }
            quote(text)
        }
        "boolean" => match t.to_ascii_lowercase().as_str() {
            "true" | "1" | "yes" | "on" => "true".into(),
            "false" | "0" | "no" | "off" => "false".into(),
            _ => return Err("A boolean must be true or false".into()),
        },
        "int32" => t.parse::<i32>().map_err(|_| format!("“{t}” is not a 32-bit integer"))?.to_string(),
        "uint32" => format!("uint32 {}", t.parse::<u32>().map_err(|_| format!("“{t}” is not an unsigned 32-bit integer"))?),
        "int64" => format!("int64 {}", t.parse::<i64>().map_err(|_| format!("“{t}” is not a 64-bit integer"))?),
        "uint64" => format!("uint64 {}", t.parse::<u64>().map_err(|_| format!("“{t}” is not an unsigned 64-bit integer"))?),
        "double" => {
            let f: f64 = t.parse().map_err(|_| format!("“{t}” is not a number"))?;
            if !f.is_finite() {
                return Err("The number must be finite".into());
            }
            let s = format!("{f:?}");
            if s.contains('.') || s.contains('e') { s } else { format!("{s}.0") }
        }
        _ => {
            if t.is_empty() {
                return Err("Enter a GVariant value, e.g. 'text', 42, true or ['a', 'b']".into());
            }
            if t.contains('\0') || t.contains('\n') {
                return Err("GVariant text must be a single line".into());
            }
            check_balanced(t)?;
            t.to_string()
        }
    };
    Ok(if gv.starts_with('-') { format!(" {gv}") } else { gv })
}

/// Cheap structural check so obviously broken text is caught before dconf sees it.
fn check_balanced(t: &str) -> Result<(), String> {
    let mut stack = Vec::new();
    let mut quote: Option<char> = None;
    let mut esc = false;
    for c in t.chars() {
        if let Some(q) = quote {
            if esc {
                esc = false;
            } else if c == '\\' {
                esc = true;
            } else if c == q {
                quote = None;
            }
            continue;
        }
        match c {
            '\'' | '"' => quote = Some(c),
            '[' | '(' | '{' | '<' => stack.push(c),
            ']' | ')' | '}' | '>' => {
                let open = stack.pop().ok_or("Unbalanced brackets")?;
                if !matches!((open, c), ('[', ']') | ('(', ')') | ('{', '}') | ('<', '>')) {
                    return Err("Unbalanced brackets".into());
                }
            }
            _ => {}
        }
    }
    if quote.is_some() {
        return Err("Unterminated string".into());
    }
    if !stack.is_empty() {
        return Err("Unbalanced brackets".into());
    }
    Ok(())
}

/// Parse `dconf dump` output: `[section]` headers (relative paths, `/` = the dumped dir) and `key=value` lines.
pub fn parse_keyfile(text: &str) -> Vec<(String, Vec<(String, String)>)> {
    let mut out: Vec<(String, Vec<(String, String)>)> = Vec::new();
    for line in text.lines() {
        let l = line.trim_end();
        if l.trim().is_empty() || l.starts_with('#') {
            continue;
        }
        if l.starts_with('[') && l.ends_with(']') {
            out.push((l[1..l.len() - 1].to_string(), Vec::new()));
        } else if let Some(i) = l.find('=') {
            if let Some(sec) = out.last_mut() {
                sec.1.push((l[..i].to_string(), l[i + 1..].to_string()));
            }
        }
    }
    out
}

/// Parse `gsettings list-recursively` lines: `schema key value…`.
pub fn parse_gsettings_line(line: &str) -> Option<(&str, &str, &str)> {
    let mut it = line.splitn(3, ' ');
    let s = it.next()?;
    let k = it.next()?;
    let v = it.next()?;
    if s.is_empty() || k.is_empty() {
        return None;
    }
    Some((s, k, v))
}

/// dconf directory path: `/a/b/` (leading and trailing slash, safe segments).
pub fn check_dir(p: &str) -> Result<(), String> {
    if !p.starts_with('/') || !p.ends_with('/') || p.contains("//") {
        return Err(format!("Invalid dconf directory “{p}”"));
    }
    for seg in p.trim_matches('/').split('/').filter(|s| !s.is_empty()) {
        check_segment(seg)?;
    }
    Ok(())
}

/// One dconf path segment or key name.
pub fn check_segment(s: &str) -> Result<(), String> {
    if s.is_empty() || s.len() > 255 || !s.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.')) {
        return Err(format!("“{s}” is not a valid dconf name (letters, digits, - _ . only)"));
    }
    Ok(())
}

/// GSettings schema id (`org.gnome.desktop.interface`).
pub fn check_schema(s: &str) -> Result<(), String> {
    if s.is_empty() || s.starts_with('-') || s.len() > 255 || !s.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.')) {
        return Err(format!("“{s}” is not a valid schema id"));
    }
    Ok(())
}

// ── Dotted trees (GSettings schemas, macOS domains) ───────────────────────

/// Children of `prefix` ("" = root) in a list of dotted names.
/// Each child: (segment, full dotted path, is an item itself, has deeper items).
pub fn dotted_children(names: &[String], prefix: &str) -> Vec<(String, String, bool, bool)> {
    let mut map: std::collections::BTreeMap<String, (bool, bool)> = std::collections::BTreeMap::new();
    let pre = if prefix.is_empty() { String::new() } else { format!("{prefix}.") };
    for n in names {
        let Some(rest) = n.strip_prefix(&pre) else { continue };
        if rest.is_empty() {
            continue;
        }
        let (seg, deeper) = match rest.find('.') {
            Some(i) => (&rest[..i], true),
            None => (rest, false),
        };
        let e = map.entry(seg.to_string()).or_insert((false, false));
        if deeper {
            e.1 = true;
        } else {
            e.0 = true;
        }
    }
    let mut v: Vec<_> = map.into_iter().map(|(seg, (item, deeper))| (seg.clone(), format!("{pre}{seg}"), item, deeper)).collect();
    v.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()));
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn infers_kinds() {
        assert_eq!(infer_kind("true"), "boolean");
        assert_eq!(infer_kind("'Adwaita'"), "string");
        assert_eq!(infer_kind("uint32 5"), "uint32");
        assert_eq!(infer_kind("-3"), "int32");
        assert_eq!(infer_kind("1.5"), "double");
        assert_eq!(infer_kind("['a', 'b']"), "string[]");
        assert_eq!(infer_kind("@as []"), "string[]");
        assert_eq!(infer_kind("[1, 2]"), "array");
        assert_eq!(infer_kind("(1, 'x')"), "tuple");
        assert_eq!(infer_kind("{'k': <1>}"), "dict");
    }

    #[test]
    fn quoting_round_trips() {
        for s in ["plain", "it's", "back\\slash", ""] {
            assert_eq!(unquote(&quote(s)).as_deref(), Some(s));
        }
        assert_eq!(unquote("\"dq\""), Some("dq".into()));
        assert_eq!(unquote("'a' + 'b'"), None);
        assert_eq!(unquote("42"), None);
    }

    #[test]
    fn validates_input_by_kind() {
        assert_eq!(parse_input("string", "it's").unwrap(), "'it\\'s'");
        assert_eq!(parse_input("boolean", "On").unwrap(), "true");
        assert!(parse_input("boolean", "maybe").is_err());
        assert_eq!(parse_input("int32", "-5").unwrap(), " -5", "leading dash is padded");
        assert!(parse_input("int32", "3000000000").is_err());
        assert_eq!(parse_input("uint32", "7").unwrap(), "uint32 7");
        assert!(parse_input("uint32", "-1").is_err());
        assert_eq!(parse_input("double", "2").unwrap(), "2.0");
        assert!(parse_input("double", "NaN").is_err());
        assert_eq!(parse_input("string[]", "['a', 'b']").unwrap(), "['a', 'b']");
        assert!(parse_input("gvariant", "['a'").is_err());
        assert!(parse_input("gvariant", "'unterminated").is_err());
        assert!(parse_input("gvariant", "").is_err());
    }

    #[test]
    fn parses_dconf_dump() {
        let t = "[/]\ngtk-theme='Adwaita'\nclock-show-seconds=true\n\n[sub/dir]\nx=1\n";
        let k = parse_keyfile(t);
        assert_eq!(k.len(), 2);
        assert_eq!(k[0].0, "/");
        assert_eq!(k[0].1[0], ("gtk-theme".into(), "'Adwaita'".into()));
        assert_eq!(k[1].0, "sub/dir");
    }

    #[test]
    fn parses_gsettings_lines() {
        assert_eq!(parse_gsettings_line("org.gnome.desktop.interface gtk-theme 'Yaru'"), Some(("org.gnome.desktop.interface", "gtk-theme", "'Yaru'")));
        assert_eq!(parse_gsettings_line("org.x key ['a', 'b c']").unwrap().2, "['a', 'b c']");
        assert_eq!(parse_gsettings_line("bad"), None);
    }

    #[test]
    fn path_validation() {
        assert!(check_dir("/org/gnome/desktop/").is_ok());
        assert!(check_dir("/").is_ok());
        assert!(check_dir("org/").is_err());
        assert!(check_dir("/org//x/").is_err());
        assert!(check_dir("/org/x y/").is_err());
        assert!(check_segment("gtk-theme").is_ok());
        assert!(check_schema("org.gnome.desktop.interface").is_ok());
        assert!(check_schema("-org").is_err());
        assert!(check_schema("org;rm").is_err());
    }

    #[test]
    fn dotted_tree() {
        let names: Vec<String> = ["org.gnome.desktop.interface", "org.gnome.desktop", "org.gnome.mutter", "com.apple.dock", "loginwindow"].iter().map(|s| s.to_string()).collect();
        let root = dotted_children(&names, "");
        assert_eq!(root.iter().map(|c| c.0.as_str()).collect::<Vec<_>>(), ["com", "loginwindow", "org"]);
        assert_eq!(root[1], ("loginwindow".into(), "loginwindow".into(), true, false));
        let g = dotted_children(&names, "org.gnome");
        assert_eq!(g[0], ("desktop".into(), "org.gnome.desktop".into(), true, true));
        assert_eq!(g[1], ("mutter".into(), "org.gnome.mutter".into(), true, false));
    }
}
