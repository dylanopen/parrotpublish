pub fn md_to_html(markdown: &str) -> String {
    let parser = pulldown_cmark::Parser::new_ext(markdown, pulldown_cmark::Options::all());
    let mut html_output = String::new();
    pulldown_cmark::html::push_html(&mut html_output, parser);

    html_output
}

pub fn get_title(markdown: &str) -> String {
    match markdown.lines().next() {
        Some(first_line) => first_line.trim_start_matches("# "),
        None => {
            println!("A page does not have a title!"); // TODO: provide the link to the page in the error.
            "Untitled page"
        },
    }.to_owned()
}
