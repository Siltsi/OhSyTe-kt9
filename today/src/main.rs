use dirs;
use std::path::PathBuf;
use std::fs;

use today::Config;

// Gets the configuration directory path for `app_name`.
// If the directory does not exist, tries to create it.
// Returns an optional `PathBuf` containing the directory path,
// or `None` if the directory can't be created.
fn get_config_path(app_name: &str) -> Option<PathBuf> {
    if let Some(config_dir) = dirs::config_dir() {
        let config_path = config_dir.join(app_name);
        if !config_path.exists() {
            if let Err(_) = fs::create_dir(&config_path) {
                eprintln!("Unable to create config directory for {}", app_name);
                return None;
            } else {
                println!("Config directory created for {}", app_name);
            }
        }
        return Some(config_path);
    }
    None
}

fn main() {
    const APP_NAME: &str = "today";

    let config_path = match get_config_path(APP_NAME) {
        Some(config_path) => config_path,
        None => {
            eprintln!("Unable to get config path");
            return;
        }
    };
    let toml_path = config_path.join(format!("{}.toml", APP_NAME));
    println!("Looking for configuration file '{}'", &toml_path.display());
    let config_str = match fs::read_to_string(toml_path) {
        Ok(config_str) => config_str,
        Err(error) => {
            eprintln!("Couldn't read file: {}", error);
            return;
        }
    };
    let config: Config = match toml::from_str(&config_str) {
        Ok(config) => config,
        Err(error) => {
            eprintln!("Invalid configuration: {}", error);
            return;
        }
    };
    println!("config: {:#?}", config);

    if let Err(e) = today::run(&config, &config_path) {
        eprintln!("Error: {}", e);
        return;
    }
}
