//! Windows registry read helpers for Plugin Alliance Ampeg.

pub const APP_KEY: &str = "Software\\Plugin\\Plugin Alliance Ampeg";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Plugin Alliance Ampeg";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Plugin Alliance Ampeg") },
        RegValue { name: "Version",     value: String::from("v1.7.12") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Plugin Alliance Ampeg") },
        RegValue { name: "Publisher",       value: String::from("Plugin") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Plugin Alliance Ampeg\\uninstall.exe\"") },
    ]
}
