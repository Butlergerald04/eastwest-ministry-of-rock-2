//! Windows registry read helpers for Eastwest Ministry Of Rock 2.

pub const APP_KEY: &str = "Software\\Eastwest\\Eastwest Ministry Of Rock 2";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Eastwest Ministry Of Rock 2";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Eastwest Ministry Of Rock 2") },
        RegValue { name: "Version",     value: String::from("v4.6.17") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Eastwest Ministry Of Rock 2") },
        RegValue { name: "Publisher",       value: String::from("Eastwest") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Eastwest Ministry Of Rock 2\\uninstall.exe\"") },
    ]
}
