//! Windows registry read helpers for Sqlyog Ultimate 13.

pub const APP_KEY: &str = "Software\\Sqlyog\\Sqlyog Ultimate 13";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Sqlyog Ultimate 13";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Sqlyog Ultimate 13") },
        RegValue { name: "Version",     value: String::from("v1.4.21") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Sqlyog Ultimate 13") },
        RegValue { name: "Publisher",       value: String::from("Sqlyog") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Sqlyog Ultimate 13\\uninstall.exe\"") },
    ]
}
