//! Windows registry read helpers for Stata Mp 18.

pub const APP_KEY: &str = "Software\\Stata\\Stata Mp 18";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Stata Mp 18";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Stata Mp 18") },
        RegValue { name: "Version",     value: String::from("v1.7.20") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Stata Mp 18") },
        RegValue { name: "Publisher",       value: String::from("Stata") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Stata Mp 18\\uninstall.exe\"") },
    ]
}
