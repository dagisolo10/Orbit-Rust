pub mod constants;
pub mod types;
pub mod utils;

use pathdiff;
use serde::Deserialize;
use std::{
    collections::HashMap,
    ffi::OsStr,
    fs::{DirEntry, read_dir, read_to_string},
    io::Error,
    path::{Path, PathBuf},
};

#[derive(Debug, Deserialize)]
pub struct Package {
    pub name: String,
    pub version: String,
}

#[derive(Debug, Deserialize)]
pub struct Workspace {
    #[serde(skip)]
    pub packages: Vec<Package>,
    pub members: Vec<String>,
    pub resolver: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ProjectManifest {
    pub package: Option<Package>,
    pub workspace: Option<Workspace>,
}

#[derive(Debug, Default)]
pub struct ScanResult {
    pub projects: HashMap<PathBuf, Package>,
    pub workspaces: HashMap<PathBuf, Workspace>,
}

fn find_manifest_entry<'a>(
    entries: &'a [Result<DirEntry, std::io::Error>],
    lang_markers: &[&str],
) -> Option<&'a DirEntry> {
    entries.iter().find_map(|entry| {
        let Ok(entry) = entry else {
            return None;
        };

        lang_markers
            .iter()
            .any(|marker| entry.file_name() == OsStr::new(marker))
            .then_some(entry)
    })
}

fn read_and_parse_manifest(path: &Path) -> Result<ProjectManifest, String> {
    let contents = read_to_string(path).map_err(|err| format!("Failed to read file: {err}"))?;
    let manifest = toml::from_str(&contents).map_err(|err| format!("Invalid TOML: {err}"))?;

    Ok(manifest)
}

fn map_manifest(dir: &Path, manifest: ProjectManifest, result: &mut ScanResult) {
    if let Some(package) = manifest.package {
        result.projects.insert(dir.to_path_buf(), package);
    } else if let Some(workspace) = manifest.workspace {
        result.workspaces.insert(dir.to_path_buf(), workspace);
    }
}

pub fn walk(dir: &Path, lang_markers: &Vec<&str>, result: &mut ScanResult) {
    let Ok(entries) = read_dir(dir) else {
        eprintln!("Failed to scan {dir:?}");
        return;
    };

    let entries: Vec<Result<DirEntry, Error>> = entries.collect();

    if let Some(entry) = find_manifest_entry(&entries, lang_markers) {
        let manifest_path = entry.path();

        match read_and_parse_manifest(&manifest_path) {
            Ok(manifest) => map_manifest(dir, manifest, result),
            Err(err) => {
                eprintln!("Failed to parse manifest {manifest_path:?}: {err}");
            }
        }
    }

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
            walk(&path, lang_markers, result);
        }
    }
}

pub fn partition(scan_result: &mut ScanResult) {
    let projects = std::mem::take(&mut scan_result.projects);

    for (package_path, package) in projects {
        let mut package = Some(package);

        for (workspace_path, workspace) in &mut scan_result.workspaces {
            let Some(relative_path) = pathdiff::diff_paths(&package_path, workspace_path) else {
                continue;
            };

            let is_inside = relative_path != Path::new("")
                && relative_path != Path::new("..")
                && !relative_path.starts_with("..");

            if is_inside {
                workspace.packages.push(package.take().unwrap());
                break;
            }
        }

        if let Some(package) = package {
            scan_result.projects.insert(package_path, package);
        }
    }
}
