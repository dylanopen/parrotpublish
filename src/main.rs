pub mod config;
pub mod ignore;
pub mod reader;
pub mod file;
pub mod doc;
pub mod link;
pub mod writer;

use std::fs;

use self::config::Config;

fn main() {
    let config = Config::load();
    let mut docs = reader::read_docs(&config);
    link::load_links(&mut docs);
    let template_page = fs::read_to_string(config.templates.page.clone())
        .expect("\u{1b}[91mCould not find the specified page template file");
    for (name, doc) in docs {
        writer::write_html(&name, &doc, &config, &template_page);
    }
}
