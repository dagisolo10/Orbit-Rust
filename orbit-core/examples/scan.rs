use orbit_core::{types, utils, walk};
use std::path;

fn main() {
    let root_dir = utils::get_root_directory(&["Projects"]);

    let config = types::ScanConfig {
        languages: vec![types::Language::Rust, types::Language::JavaScript],
    };

    let lang_markers = utils::get_language_marker(&config);

    println!("{:#?}", walk(path::Path::new(&root_dir), &lang_markers),);
}
