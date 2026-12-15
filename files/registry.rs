//! Windows registry read helpers for Dxtory Pro.

pub const APP_KEY: &str = "Software\\Dxtory\\Dxtory Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Dxtory Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Dxtory Pro") },
        RegValue { name: "Version",     value: String::from("v1.7.24") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Dxtory Pro") },
        RegValue { name: "Publisher",       value: String::from("Dxtory") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Dxtory Pro\\uninstall.exe\"") },
    ]
}
