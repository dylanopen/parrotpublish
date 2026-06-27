pub mod config;
pub mod doc;
pub mod file;
pub mod ignore;
pub mod link;
pub mod reader;
pub mod writer;
pub mod format;

use std::fs;

use self::config::Config;

fn main() {
    let config = Config::load();
    _ = fs::remove_dir_all(&config.directories.output);
    _ = fs::create_dir_all(&config.directories.output);
    _ = file::copy_dir_all(&config.directories.r#static, &config.directories.output);

    let mut docs = reader::read_docs(&config);
    link::load_links(&mut docs);

    let template_page = fs::read_to_string(config.templates.page.clone())
        .expect("\u{1b}[91mCould not find the specified page template file");
    for (name, doc) in docs {
        writer::write_html(&name, &doc, &config, &template_page);
    }
}
