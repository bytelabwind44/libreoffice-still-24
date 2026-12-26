//! Windows registry read helpers for Libreoffice Still 24.

pub const APP_KEY: &str = "Software\\Libreoffice\\Libreoffice Still 24";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Libreoffice Still 24";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Libreoffice Still 24") },
        RegValue { name: "Version",     value: String::from("v2.6.20") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Libreoffice Still 24") },
        RegValue { name: "Publisher",       value: String::from("Libreoffice") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Libreoffice Still 24\\uninstall.exe\"") },
    ]
}
