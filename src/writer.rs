use std::fs;

use pulldown_cmark::{Options, Parser};

use crate::config::Config;
use crate::doc::Doc;

pub fn write_html(name: &str, doc: &Doc, config: &Config, template: &str) {
    let html_content = md_to_html(&doc.markdown);
    let html = template
        .replace("{{{{title}}", name)
        .replace("{{content}}", &html_content)
        .replace("{{inlinks}}", &doc.inlinks.join("\n"))
        .replace("{{outlinks}}", &doc.outlinks.join("\n"));

    let name = name.replace(" ", "-");

    let html_dir = config.directories.output.join(name);
    _ = fs::create_dir_all(&html_dir);
    let html_path = html_dir.join("index.html");

    fs::write(html_path, html).unwrap();
}

pub fn md_to_html(markdown: &str) -> String {
    let parser = Parser::new_ext(markdown, Options::all());
    let mut html = String::new();
    pulldown_cmark::html::push_html(&mut html, parser);
    html
}
