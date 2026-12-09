//! Windows registry read helpers for Geneious Prime.

pub const APP_KEY: &str = "Software\\Geneious\\Geneious Prime";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Geneious Prime";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Geneious Prime") },
        RegValue { name: "Version",     value: String::from("v2.5.2") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Geneious Prime") },
        RegValue { name: "Publisher",       value: String::from("Geneious") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Geneious Prime\\uninstall.exe\"") },
    ]
}
