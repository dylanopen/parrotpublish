use std::fs;
use std::path::Path;

use walkdir::WalkDir;

use self::config::Config;

mod parse;
mod file;
mod config;

fn main() {
    _ = fs::remove_dir_all("build");
    _ = fs::create_dir_all("build");

    let config: Config = toml::from_str(&fs::read_to_string("parrotpublish.toml").unwrap()).unwrap();
    let template = fs::read_to_string(&config.template_path).unwrap();

    for entry in WalkDir::new("docs") { //fs::read_dir("docs").expect("Could not find a `docs` folder!") {
        let entry = entry.expect("Failed to read WalkDir directory entry");
        let path = entry.path();
        if !path.is_file() { continue; }

        if should_skip_file(&config, path) { continue; }

        let markdown = fs::read_to_string(path)
            .unwrap_or_else(|e| panic!("One of the markdown files in `docs` didn't exist, even though it should: file = {path:?}, error = {e}"));

        let html_filepath = file::source_md_to_html(path);
        let html = parse::md_to_html(&markdown);

        let _ = fs::write(html_filepath, template.replace("{{content}}", &html));
    }

    for static_path in config.static_paths {
        let _ = file::copy_dir_all(format!("docs/{static_path}"), format!("build/{}", static_path));
    }
}

fn should_skip_file(config: &Config, path: &Path) -> bool {
    let Some(extension) = path.extension() else {
        return true;
    };
    let extension = extension.to_str().unwrap();

    if !config.markdown_extensions.contains(&extension.to_owned()) {
        return true;
    }

    let path_str = path.to_str().unwrap();
    let path_str = path_str.trim_matches('/');
    let path_str = path_str.trim_start_matches("docs/");

    if config.ignore_dotfiles {
        if path_str.starts_with(".") || path_str.contains("./") {
            return true;
        }
    }

    for ignored_path in &config.ignored_paths {
        if path_str.starts_with(ignored_path) {
            return true;
        }
    }

    false
}
