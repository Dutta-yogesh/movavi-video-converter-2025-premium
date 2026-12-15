//! Windows registry read helpers for Movavi Video Converter 2025 Premium.

pub const APP_KEY: &str = "Software\\Movavi\\Movavi Video Converter 2025 Premium";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Movavi Video Converter 2025 Premium";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Movavi Video Converter 2025 Premium") },
        RegValue { name: "Version",     value: String::from("v4.6.21") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Movavi Video Converter 2025 Premium") },
        RegValue { name: "Publisher",       value: String::from("Movavi") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Movavi Video Converter 2025 Premium\\uninstall.exe\"") },
    ]
}
