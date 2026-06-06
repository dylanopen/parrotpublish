use serde::Deserialize;


#[derive(Deserialize)]
pub struct Config {
    pub name: String,
    pub static_paths: Vec<String>,
    pub ignored_paths: Vec<String>,
    pub markdown_extensions: Vec<String>,
    pub ignore_dotfiles: bool,
    pub template_path: String,
}
