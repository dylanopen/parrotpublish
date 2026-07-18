use std::fs;

use pulldown_cmark::{Options, Parser};
use regex::{Captures, Regex};

use crate::config::Config;
use crate::doc::Doc;

pub fn write_html(name: &str, doc: &Doc, config: &Config, template: &str) {
    let html_content = md_to_html(&doc.markdown);
    let html_content = replace_math(&html_content);
    let html_content = sanitize_local_links(&html_content);
    let html_content = tag_dead_links(&html_content);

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
    let html_content = inline_math_rx
        .replace_all(html_content, "<im>$1</im>")
        .into_owned();

    let block_math_rx = Regex::new(r#"(?s)<span class="math math-display">(.*?)</span>"#).unwrap();
    block_math_rx
        .replace_all(&html_content, "<bm>$1</bm>")
        .into_owned()
}

// Thank you gemini xD (hopefully I don't regret AI-generating this function... it's almost
// definitely completely wrong).
fn sanitize_local_links(input: &str) -> String {
    // Matches local links: href="something" where "something" doesn't start with http/https
    // Captures the path in named group 'path' and the link text in 'text'
    let re = Regex::new(r#"(?i)<a\s+href=["'](?P<path>[^"':]+)["']>(?P<text>.*?)</a>"#).unwrap();

    // We use a closure to process every match dynamically
    let result = re.replace_all(input, |caps: &Captures| {
        let path = &caps["path"];
        let text = &caps["text"];

        // If it's already a properly formatted root-relative path, skip modification
        if path.starts_with('/') && path.ends_with('/') && !path.contains("%20") {
            return caps[0].to_string();
        }

        // Clean the path:
        // 1. Decode %20 into spaces (or just replace %20 directly with a hyphen)
        // 2. Replace spaces with hyphens
        // 3. Trim slashes and convert to lowercase
        let cleaned_path = path
            .replace("%20", "-")
            .replace(' ', "-")
            .trim_matches('/')
            .to_lowercase();

        // Reconstruct into a clean local link format: /clean-path/
        format!(r#"<a href="/{}/">{}</a>"#, cleaned_path, text)
    });

    result.into_owned()
}

fn tag_dead_links(input: &str) -> String {
    input
        .replace("<a href=\"/deadlink-", "<a class=deadlink href=\"/")
        .replace("deadlink-", "")
}
