use std::{fs, io};
use std::path::{Path, PathBuf};

pub fn source_md_to_html(md_path: &Path) -> String {
        let filename = md_path.to_str().unwrap();
        let output_folder = format!("build/{}", filename.replace(".md", "").replace("docs/", ""));
        fs::create_dir_all(&output_folder).expect("Failed to create output directory");
        format!("{}/index.html", output_folder)
}

// Thanks to https://stackoverflow.com/a/65192210
pub fn copy_dir_all(src: impl AsRef<Path>, dst: impl AsRef<Path>) -> io::Result<()> {
    fs::create_dir_all(&dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let ty = entry.file_type()?;
        if ty.is_dir() {
            copy_dir_all(entry.path(), dst.as_ref().join(entry.file_name()))?;
        } else {
            fs::copy(entry.path(), dst.as_ref().join(entry.file_name()))?;
        }
    }
    Ok(())
}

