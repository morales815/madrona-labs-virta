//! Windows registry read helpers for Madrona Labs Virta.

pub const APP_KEY: &str = "Software\\Madrona\\Madrona Labs Virta";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Madrona Labs Virta";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Madrona Labs Virta") },
        RegValue { name: "Version",     value: String::from("v2.1.0") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Madrona Labs Virta") },
        RegValue { name: "Publisher",       value: String::from("Madrona") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Madrona Labs Virta\\uninstall.exe\"") },
    ]
}
