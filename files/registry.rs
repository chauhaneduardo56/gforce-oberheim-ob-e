//! Windows registry read helpers for Gforce Oberheim Ob E.

pub const APP_KEY: &str = "Software\\Gforce\\Gforce Oberheim Ob E";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Gforce Oberheim Ob E";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Gforce Oberheim Ob E") },
        RegValue { name: "Version",     value: String::from("v1.0.11") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Gforce Oberheim Ob E") },
        RegValue { name: "Publisher",       value: String::from("Gforce") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Gforce Oberheim Ob E\\uninstall.exe\"") },
    ]
}
