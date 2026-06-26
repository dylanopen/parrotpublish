pub mod config;
pub mod ignore;

use walkdir::WalkDir;

use self::config::Config;

fn main() {
    let config = Config::load();
    for file in WalkDir::new(&config.directories.docs).into_iter().filter_map(|e| e.ok()) {
        if ignore::should_ignore_doc(file.path(), &config) { continue; }
        println!("{}", file.path().display());
    }
}
