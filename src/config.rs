use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;

const CONFIG_FILE: &str = "parrotpublish.toml";

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Config {
    pub markdown_extensions: Vec<String>,
    pub directories: ConfigDirectories,
    pub ignore: ConfigIgnore,
    pub templates: ConfigTemplates,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct ConfigDirectories {
    pub docs: PathBuf,
    pub output: PathBuf,
    pub r#static: PathBuf,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct ConfigIgnore {
    pub dotfiles: bool,
    pub paths: Vec<String>,
    pub extensions: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct ConfigTemplates {
    pub page: PathBuf,
}

impl Config {
    pub fn load() -> Config {
        if !fs::exists(CONFIG_FILE).unwrap_or(false) {
            fs::write(CONFIG_FILE, include_str!("../res/parrotpublish.toml")).unwrap_or_else(|e| {
                panic!("There was no {CONFIG_FILE} file, and the program failed to create one: {e}")
            });
        }

        let config: Config = toml::from_str(
            &fs::read_to_string(CONFIG_FILE)
                .unwrap_or_else(|e| panic!("Failed to read {CONFIG_FILE}:\n\u{1b}[31m{e}")),
        )
        .unwrap_or_else(|e| panic!("ailed to parse {CONFIG_FILE}:\n\u{1b}[31m{e}"));

        if !fs::exists(&config.directories.docs).unwrap_or(false) {
            panic!(
                "The docs directory, '{:?}', specified in the {CONFIG_FILE} does not exist or cannot be accessed.",
                &config.directories.docs
            );
        }
        if !fs::exists(&config.directories.output).unwrap_or(false) {
            let output_path = Path::new(&config.directories.output);
            fs::create_dir_all(output_path).unwrap_or_else(|e| panic!("The output directory, '{:?}', specified in the {CONFIG_FILE} could not be created: {e}", &config.directories.output));
        }
        if !fs::exists(&config.directories.r#static).unwrap_or(false) {
            panic!(
                "The static file directory, '{:?}', specified in the {CONFIG_FILE} does not exist or cannot be accessed.",
                &config.directories.r#static
            );
        }

        config
    }
}
