use std::path::Path;
use std::{fs, io};

use pathdiff::diff_paths;

use crate::config::Config;

pub fn doc_path_to_name(path: &Path, config: &Config) -> String {
    let base = config.directories.docs.canonicalize().unwrap();
    let doc = path.canonicalize().unwrap();
    diff_paths(doc, base)
        .unwrap()
        .with_extension("")
        .to_str()
        .unwrap()
        .to_owned()
}

// Source - https://stackoverflow.com/a/65192210
// Posted by Simon Buchan, modified by community. See post 'Timeline' for change history
// Retrieved 2026-06-26, License - CC BY-SA 4.0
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
