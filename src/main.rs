pub mod config;
pub mod ignore;
pub mod reader;
pub mod file;
pub mod doc;
pub mod link;

use self::config::Config;

fn main() {
    let config = Config::load();
    let mut docs = reader::read_docs(&config);
    link::load_links(&mut docs);
}
