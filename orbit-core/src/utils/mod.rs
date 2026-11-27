use crate::types::{Language, ScanConfig};
use std::env;

pub fn get_language_marker(config: &ScanConfig) -> Vec<&str> {
    let mut markers: Vec<&str> = vec![];

    config.languages.iter().for_each(|lang| match lang {
        Language::Rust => markers.push("Cargo.toml"),
        Language::JavaScript => markers.push("package.json"),
        Language::TypeScript => markers.push("package.json"),
    });

    markers
}

pub fn get_root_directory(joins: &[&str]) -> String {
    env::home_dir()
        .map(|home| home.join(joins.join("/")))
        .unwrap()
        .to_string_lossy()
        .into_owned()
}
