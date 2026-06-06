use std::fs;
use std::path::{Path, PathBuf};

pub fn source_md_to_html(md_path: &Path) -> String {
        let filename = md_path.to_str().unwrap();
        let output_folder = format!("build/{}", filename.replace(".md", "").replace("docs/", ""));
        fs::create_dir_all(&output_folder).expect("Failed to create output directory");
        format!("{}/index.html", output_folder)
}
