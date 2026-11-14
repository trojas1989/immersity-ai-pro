//! Windows registry read helpers for Immersity Ai Pro.

pub const APP_KEY: &str = "Software\\Immersity\\Immersity Ai Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Immersity Ai Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Immersity Ai Pro") },
        RegValue { name: "Version",     value: String::from("v4.8.7") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Immersity Ai Pro") },
        RegValue { name: "Publisher",       value: String::from("Immersity") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Immersity Ai Pro\\uninstall.exe\"") },
    ]
}
