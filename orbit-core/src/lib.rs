pub mod constants;
pub mod types;
pub mod utils;

use std::{ffi::OsStr, fs, path};

pub fn walk(dir: &path::Path, lang_markers: &Vec<&str>) -> Vec<path::PathBuf> {
    let mut discovered: Vec<path::PathBuf> = Vec::new();

    let Ok(entries) = fs::read_dir(dir) else {
        eprintln!("Failed to scan {dir:?}");
        return Vec::new();
    };

    for entry in entries {
        let Ok(entry) = entry else {
            eprintln!("Failed to read directory entry");
            continue;
        };

        let path = entry.path();
        let file_name = entry.file_name();

        let Ok(file_type) = entry.file_type() else {
            eprintln!("Failed to determine file type: {path:?}");
            continue;
        };

        if file_type.is_dir()
            && !constants::SKIP_NAMES
                .iter()
                .any(|name| file_name == OsStr::new(name))
        {
            discovered.extend(walk(&path, lang_markers));
        } else if file_type.is_file()
            && lang_markers
                .iter()
                .any(|marker| file_name == OsStr::new(marker))
        {
            discovered.push(path);
        }
    }

    discovered
}
