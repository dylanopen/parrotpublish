use std::fs;

use pulldown_cmark::{Options, Parser};
use regex::Regex;

use crate::config::Config;
use crate::doc::Doc;

pub fn write_html(name: &str, doc: &Doc, config: &Config, template: &str) {
    let html_content = md_to_html(&doc.markdown);
    let html_content = replace_math(&html_content);

    let html = template
        .replace("{{title}}", name)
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
    let options = Options::all();
    let parser = Parser::new_ext(markdown, options);
    let mut html = String::new();
    pulldown_cmark::html::push_html(&mut html, parser);
    html
}

pub fn replace_math(html_content: &str) -> String {
    let inline_math_rx = Regex::new(r#"(?s)<span class="math math-inline">(.*?)</span>"#).unwrap();
    let html_content = inline_math_rx.replace_all(html_content, "<im>$1</im>").into_owned();

    let block_math_rx = Regex::new(r#"(?s)<span class="math math-display">(.*?)</span>"#).unwrap();
    block_math_rx.replace_all(&html_content, "<bm>$1</bm>").into_owned()
}
