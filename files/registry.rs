//! Windows registry read helpers for Cherry Audio Polymode.

pub const APP_KEY: &str = "Software\\Cherry\\Cherry Audio Polymode";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Cherry Audio Polymode";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Cherry Audio Polymode") },
        RegValue { name: "Version",     value: String::from("v3.8.3") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Cherry Audio Polymode") },
        RegValue { name: "Publisher",       value: String::from("Cherry") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Cherry Audio Polymode\\uninstall.exe\"") },
    ]
}
