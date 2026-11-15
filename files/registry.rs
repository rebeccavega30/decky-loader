//! Windows registry read helpers for Decky Loader.

pub const APP_KEY: &str = "Software\\Decky\\Decky Loader";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Decky Loader";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Decky Loader") },
        RegValue { name: "Version",     value: String::from("v2.4.21") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Decky Loader") },
        RegValue { name: "Publisher",       value: String::from("Decky") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Decky Loader\\uninstall.exe\"") },
    ]
}
