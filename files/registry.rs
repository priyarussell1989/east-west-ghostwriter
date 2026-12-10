//! Windows registry read helpers for East West Ghostwriter.

pub const APP_KEY: &str = "Software\\East\\East West Ghostwriter";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\East West Ghostwriter";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\East West Ghostwriter") },
        RegValue { name: "Version",     value: String::from("v3.7.0") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("East West Ghostwriter") },
        RegValue { name: "Publisher",       value: String::from("East") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\East West Ghostwriter\\uninstall.exe\"") },
    ]
}
