use std::collections::HashMap;
use std::fs;

use walkdir::WalkDir;

use crate::config::Config;
use crate::doc::Doc;
use crate::ignore::should_ignore_doc;
use crate::{file, format, properties};

pub fn read_docs(config: &Config) -> HashMap<String, Doc> {
    let mut markdowns: HashMap<String, Doc> = HashMap::new();
    for file in WalkDir::new(&config.directories.docs)
        .into_iter()
        .filter_map(|e| e.ok())
    {
        let path = file.path();
        if should_ignore_doc(path, config) {
            continue;
        }
        let filename = file::doc_path_to_name(path, config);
        let markdown = fs::read_to_string(path).unwrap().to_owned();
        let markdown = format::format_markdown(&markdown);
        _ = fs::write(path, &markdown);
        let (properties, markdown) = properties::parse(&markdown);
        let doc = Doc::new(markdown.to_owned(), properties);
        markdowns.insert(filename, doc);
    }
    markdowns
}
