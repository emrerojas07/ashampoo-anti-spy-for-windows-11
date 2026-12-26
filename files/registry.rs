//! Windows registry read helpers for Ashampoo Anti Spy For Windows 11.

pub const APP_KEY: &str = "Software\\Ashampoo\\Ashampoo Anti Spy For Windows 11";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Ashampoo Anti Spy For Windows 11";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Ashampoo Anti Spy For Windows 11") },
        RegValue { name: "Version",     value: String::from("v2.0.23") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Ashampoo Anti Spy For Windows 11") },
        RegValue { name: "Publisher",       value: String::from("Ashampoo") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Ashampoo Anti Spy For Windows 11\\uninstall.exe\"") },
    ]
}
