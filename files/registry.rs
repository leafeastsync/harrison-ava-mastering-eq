//! Windows registry read helpers for Harrison Ava Mastering Eq.

pub const APP_KEY: &str = "Software\\Harrison\\Harrison Ava Mastering Eq";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Harrison Ava Mastering Eq";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Harrison Ava Mastering Eq") },
        RegValue { name: "Version",     value: String::from("v1.1.10") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Harrison Ava Mastering Eq") },
        RegValue { name: "Publisher",       value: String::from("Harrison") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Harrison Ava Mastering Eq\\uninstall.exe\"") },
    ]
}
