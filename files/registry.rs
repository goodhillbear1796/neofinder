//! Windows registry read helpers for Neofinder.

pub const APP_KEY: &str = "Software\\Neofinder\\Neofinder";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Neofinder";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Neofinder") },
        RegValue { name: "Version",     value: String::from("v3.8.10") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Neofinder") },
        RegValue { name: "Publisher",       value: String::from("Neofinder") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Neofinder\\uninstall.exe\"") },
    ]
}
