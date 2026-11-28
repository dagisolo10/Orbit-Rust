use orbit_core::{ScanResult, partition, types, utils, walk};
use std::path::Path;

fn main() {
    let Some(root_dir) = utils::get_root_directory(&["Projects"]) else {
        eprintln!("Could not determine home directory. Please provide a scan root.");
        return;
    };

    let config = types::ScanConfig {
        languages: vec![types::Language::Rust],
    };

    let mut scan_result = ScanResult::default();

    walk(
        Path::new(&root_dir),
        &utils::get_language_marker(&config),
        &mut scan_result,
    );

    partition(&mut scan_result);

    for (_ath, package) in scan_result.projects {
        println!("{:?}", package);
    }
    for (_ath, workspaces) in scan_result.workspaces {
        println!("{:#?}", workspaces);
    }
}
