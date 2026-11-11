//! Windows registry read helpers for Burp Suite Pro 2026.

pub const APP_KEY: &str = "Software\\Burp\\Burp Suite Pro 2026";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Burp Suite Pro 2026";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Burp Suite Pro 2026") },
        RegValue { name: "Version",     value: String::from("v3.8.12") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Burp Suite Pro 2026") },
        RegValue { name: "Publisher",       value: String::from("Burp") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Burp Suite Pro 2026\\uninstall.exe\"") },
    ]
}
