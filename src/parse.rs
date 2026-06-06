pub fn md_to_html(markdown: &str) -> String {
    let mut html = md_to_html_unprocessed(markdown);
    shorten_math_tags(&mut html);
    make_links_absolute(&mut html);
    html
}

pub fn shorten_math_tags(html: &mut String) {
    while html.contains("<span class=\"math math-inline\">") {
        let start = html.find("<span class=\"math math-inline\">").unwrap();
        let end = html[start..].find("</span>").unwrap() + start + "</span>".len();
        let math_content = &html[start + "<span class=\"math math-inline\">".len()..end - "</span>".len()];
        let new_math_content = format!("<mai>{}</mai>", math_content);
        html.replace_range(start..end, &new_math_content);
    }
    while html.contains("<span class=\"math math-display\">") {
        let start = html.find("<span class=\"math math-display\">").unwrap();
        let end = html[start..].find("</span>").unwrap() + start + "</span>".len();
        let math_content = &html[start + "<span class=\"math math-display\">".len()..end - "</span>".len()];
        let new_math_content = format!("<mab>{}</mab>", math_content);
        html.replace_range(start..end, &new_math_content);
    }
}

pub fn make_links_absolute(html: &mut String) {
    let mut current_pos = 0;
    while let Some(start) = html[current_pos..].find("<a href=\"") {
        // check that, if it's an internal link, it starts with a '/'
        let link_start = current_pos + start + "<a href=\"".len();
        let link_end = html[link_start..].find("\"").unwrap() + link_start;
        let link = &html[link_start..link_end];
        if !link.starts_with("http") && !link.contains(":") && !link.starts_with("/") {
            let new_link = format!("/{}", link);
            html.replace_range(link_start..link_end, &new_link);
        }
        current_pos = link_end - 1;
    }
}


pub fn md_to_html_unprocessed(markdown: &str) -> String {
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
