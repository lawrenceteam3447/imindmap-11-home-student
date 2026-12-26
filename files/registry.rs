//! Windows registry read helpers for Imindmap 11 Home Student.

pub const APP_KEY: &str = "Software\\Imindmap\\Imindmap 11 Home Student";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Imindmap 11 Home Student";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Imindmap 11 Home Student") },
        RegValue { name: "Version",     value: String::from("v1.0.9") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Imindmap 11 Home Student") },
        RegValue { name: "Publisher",       value: String::from("Imindmap") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Imindmap 11 Home Student\\uninstall.exe\"") },
    ]
}
