//! Windows registry read helpers for Cherry Audio Rackmode.

pub const APP_KEY: &str = "Software\\Cherry\\Cherry Audio Rackmode";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Cherry Audio Rackmode";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Cherry Audio Rackmode") },
        RegValue { name: "Version",     value: String::from("v3.5.4") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Cherry Audio Rackmode") },
        RegValue { name: "Publisher",       value: String::from("Cherry") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Cherry Audio Rackmode\\uninstall.exe\"") },
    ]
}
