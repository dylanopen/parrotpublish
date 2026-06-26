use std::path::Path;

use pathdiff::diff_paths;

use crate::config::Config;

pub fn doc_path_to_name(path: &Path, config: &Config) -> String {
    let base = config.directories.docs.canonicalize().unwrap();
    let doc = path.canonicalize().unwrap();
    diff_paths(doc, base).unwrap().with_extension("").to_str().unwrap().to_owned()
}
