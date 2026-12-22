//! Windows registry read helpers for Softube Amp Room Bundle.

pub const APP_KEY: &str = "Software\\Softube\\Softube Amp Room Bundle";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Softube Amp Room Bundle";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Softube Amp Room Bundle") },
        RegValue { name: "Version",     value: String::from("v3.7.22") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Softube Amp Room Bundle") },
        RegValue { name: "Publisher",       value: String::from("Softube") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Softube Amp Room Bundle\\uninstall.exe\"") },
    ]
}
