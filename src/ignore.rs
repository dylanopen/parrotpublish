use std::path::Path;

use crate::config::Config;

pub fn should_ignore_doc(path: &Path, config: &Config) -> bool {
    if path.is_dir() {
        return true;
    }
    if !config.markdown_extensions.contains(
        &path
            .extension()
            .unwrap_or_default()
            .to_str()
            .unwrap_or_default()
            .to_owned(),
    ) {
        return true;
    }
    should_ignore_static(path, config)
}

pub fn should_ignore_static(path: &Path, config: &Config) -> bool {
    if path.is_dir() {
        return true;
    }
    let path = path.to_str().unwrap();
    for part in path.split(std::path::MAIN_SEPARATOR) {
        if config.ignore.paths.contains(&part.to_string()) {
            return true;
        }
        if config.ignore.dotfiles && part.starts_with('.') {
            return true;
        }
    }
    false
}
