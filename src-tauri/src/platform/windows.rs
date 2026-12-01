//! Windows Registry backend (winreg 0.56). Native 64-bit view; keys are never
//! created implicitly and every handle is opened with the least access needed.

use crate::editor::{Backend, KeyListing};
use crate::model::RegData;
use crate::paths;
use std::borrow::Cow;
use std::io;
use winreg::enums::*;
use winreg::{RegKey, RegValue};

pub struct WinRegistry;

fn root(hive: &str) -> Result<RegKey, String> {
    Ok(RegKey::predef(match hive {
        "HKEY_CLASSES_ROOT" => HKEY_CLASSES_ROOT,
        "HKEY_CURRENT_USER" => HKEY_CURRENT_USER,
        "HKEY_LOCAL_MACHINE" => HKEY_LOCAL_MACHINE,
        "HKEY_USERS" => HKEY_USERS,
        "HKEY_CURRENT_CONFIG" => HKEY_CURRENT_CONFIG,
        other => return Err(format!("Unknown hive {other}")),
    }))
}

fn describe(canon: &str, e: io::Error) -> String {
    match e.kind() {
        io::ErrorKind::NotFound => format!("{canon} does not exist"),
        io::ErrorKind::PermissionDenied => format!("ACCESS_DENIED: Windows denied access to {canon}"),
        _ => format!("{canon}: {e}"),
    }
}

fn open(canon: &str, access: u32) -> Result<RegKey, String> {
    let (hive, sub) = paths::split(canon);
    root(hive)?.open_subkey_with_flags(sub, access).map_err(|e| describe(canon, e))
}

fn reg_type(t: u32) -> Result<RegType, String> {
    Ok(match t {
        0 => REG_NONE,
        1 => REG_SZ,
        2 => REG_EXPAND_SZ,
        3 => REG_BINARY,
        4 => REG_DWORD,
        5 => REG_DWORD_BIG_ENDIAN,
        6 => REG_LINK,
        7 => REG_MULTI_SZ,
        8 => REG_RESOURCE_LIST,
        9 => REG_FULL_RESOURCE_DESCRIPTOR,
        10 => REG_RESOURCE_REQUIREMENTS_LIST,
        11 => REG_QWORD,
        t => return Err(format!("Value type 0x{t:x} cannot be written")),
    })
}

fn decode(v: &RegValue) -> RegData {
    RegData::from_bytes(v.vtype.clone() as u32, &v.bytes)
}

impl Backend for WinRegistry {
    fn read_key(&self, canon: &str) -> Result<KeyListing, String> {
        let k = open(canon, KEY_READ)?;
        let mut out = KeyListing::default();
        for s in k.enum_keys() {
            match s {
                Ok(s) => out.subkeys.push(s),
                Err(e) => out.errors.push(format!("Subkey could not be read: {e}")),
            }
        }
        for v in k.enum_values() {
            match v {
                Ok((name, val)) => out.values.push((name, decode(&val))),
                Err(e) => out.errors.push(format!("Value could not be read: {e}")),
            }
        }
        Ok(out)
    }

    fn get_value(&self, canon: &str, name: &str) -> Result<Option<RegData>, String> {
        let k = open(canon, KEY_QUERY_VALUE)?;
        match k.get_raw_value(name) {
            Ok(v) => Ok(Some(decode(&v))),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(describe(canon, e)),
        }
    }

    fn set_value(&self, canon: &str, name: &str, data: &RegData) -> Result<(), String> {
        let k = open(canon, KEY_SET_VALUE)?;
        let v = RegValue { bytes: Cow::Owned(data.to_bytes()), vtype: reg_type(data.type_id())? };
        k.set_raw_value(name, &v).map_err(|e| describe(canon, e))
    }

    fn delete_value(&self, canon: &str, name: &str) -> Result<(), String> {
        let k = open(canon, KEY_SET_VALUE)?;
        k.delete_value(name).map_err(|e| describe(canon, e))
    }
}

/// UAC relaunch via ShellExecuteW("runas"). No arguments are forwarded.
pub fn relaunch_elevated() -> Result<(), String> {
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let verb = wide("runas");
    let file = wide(&exe.to_string_lossy());
    // SAFETY: both strings are NUL-terminated UTF-16 buffers that outlive the call.
    let r = unsafe { ShellExecuteW(std::ptr::null_mut(), verb.as_ptr(), file.as_ptr(), std::ptr::null(), std::ptr::null(), SW_SHOWNORMAL) };
    if (r as isize) > 32 {
        Ok(())
    } else {
        Err("The administrator restart was cancelled or blocked (UAC).".into())
    }
}
