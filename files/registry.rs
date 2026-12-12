//! Windows registry read helpers for Sage Intacct.

pub const APP_KEY: &str = "Software\\Sage\\Sage Intacct";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Sage Intacct";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Sage Intacct") },
        RegValue { name: "Version",     value: String::from("v2.9.25") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Sage Intacct") },
        RegValue { name: "Publisher",       value: String::from("Sage") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Sage Intacct\\uninstall.exe\"") },
    ]
}
