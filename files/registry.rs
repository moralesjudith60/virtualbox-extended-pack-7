//! Windows registry read helpers for Virtualbox Extended Pack 7.

pub const APP_KEY: &str = "Software\\Virtualbox\\Virtualbox Extended Pack 7";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Virtualbox Extended Pack 7";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Virtualbox Extended Pack 7") },
        RegValue { name: "Version",     value: String::from("v4.3.12") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Virtualbox Extended Pack 7") },
        RegValue { name: "Publisher",       value: String::from("Virtualbox") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Virtualbox Extended Pack 7\\uninstall.exe\"") },
    ]
}
