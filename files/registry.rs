//! Windows registry read helpers for Uad Ampex Atr 102.

pub const APP_KEY: &str = "Software\\Uad\\Uad Ampex Atr 102";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Uad Ampex Atr 102";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Uad Ampex Atr 102") },
        RegValue { name: "Version",     value: String::from("v4.6.1") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Uad Ampex Atr 102") },
        RegValue { name: "Publisher",       value: String::from("Uad") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Uad Ampex Atr 102\\uninstall.exe\"") },
    ]
}
