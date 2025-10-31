// User settings & paths

use std::fs;
use serde::Deserialize;
use std::path::PathBuf;
use std::collections::HashMap;

/// Represents the full configuration of the cleaner/analyzer
#[derive(Debug, Deserialize)]
pub struct Config {
    /// Optional quarantine path for deleted files
    pub quarantine: Option<PathBuf>,
    /// File categories mapping
    pub categories: HashMap<String, Vec<String>>,
}

impl Config {
    /// Loads and parses the config file (e.g. categories.json)
    pub fn load(path: &str) -> Self {
        if !std::path::Path::new(path).exists() {
            panic!(" Config file not found: {}. Please create categories.json.", path);
        }
        let data = fs::read_to_string(path)
            .expect(" Failed to read configuration file.");
        serde_json::from_str(&data).expect(" Invalid JSON structure in config.")
    }

    /// Returns quarantine folder path if defined
    pub fn quarantine_path(&self) -> Option<&PathBuf> {
        self.quarantine.as_ref()
    }
}
