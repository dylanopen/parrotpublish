use std::fs;

use walkdir::WalkDir;

mod parse;
mod file;

fn main() {
    _ = fs::remove_dir_all("build");
    _ = fs::create_dir_all("build");

    for entry in WalkDir::new("docs") { //fs::read_dir("docs").expect("Could not find a `docs` folder!") {
        let entry = entry.expect("Failed to read WalkDir directory entry");
        let path = entry.path();
        if !path.is_file() { continue; }
        let markdown = fs::read_to_string(path)
            .unwrap_or_else(|e| panic!("One of the markdown files in `docs` didn't exist, even though it should: file = {path:?}, error = {e}"));

        let html = parse::md_to_html(&markdown);

        let html_filepath = file::source_md_to_html(path);

        let _ = fs::write(html_filepath, html);
    }
}
