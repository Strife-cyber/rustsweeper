// Categorizes & summarizes results
// Analyzes scanned files by categorizing and summarizing their sizes and counts.

use std::collections::HashMap;
use serde::Serialize;
use crate::config::Config;
use crate::scanner::FileEntry;

/// Holds summary info for a given category:
/// - total size in bytes
/// - number of files in that category
#[derive(Debug, Default, Serialize, Clone)]
pub struct CategoryStats {
    pub total_size: u64,
    pub file_count: usize,
}

/// The overall analysis summary.
#[derive(Debug, Serialize, Clone)]
pub struct AnalysisResult {
    pub total_size: u64,
    pub total_files: usize,
    pub by_category: HashMap<String, CategoryStats>
}

/// Détermine la catégorie d'un fichier depuis la configuration
pub fn categorize_file(path: &str, config: &Config) -> String {
    let lower = path.to_lowercase();

    for (category, extensions) in &config.categories {
        if extensions.iter().any(|ext| lower.ends_with(ext)) {
            return category.clone();
        }
    }

    "Others".into()
}

/// Main analysis function.
/// Takes a list of FileEntry results (from scanner) and produces summarized statistics.
pub fn analyze_files(entries: &[FileEntry], config: &Config) -> AnalysisResult {
    let mut result = AnalysisResult {
        total_size: 0,
        total_files: 0,
        by_category: HashMap::new()
    };

    for entry in entries {
        // Ignore directories; we only categorize files
        if entry.is_dir {
            continue;
        }

        // Categorize based on file extension
        let category = categorize_file(&entry.path, config);

        // Get or insert the category stats in the HashMap
        let stats = result.by_category.entry(category).or_default();

        // Update stats
        stats.file_count += 1;
        stats.total_size += entry.size_bytes;

        // Update overall totals
        result.total_files += 1;
        result.total_size += entry.size_bytes;
    }

    result
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::scanner::FileEntry;
    use std::collections::HashMap;

    fn mock_config() -> Config {
        let mut map = HashMap::new();
        map.insert("Documents".to_string(), vec![".txt".into(), ".pdf".into()]);
        map.insert("Images".to_string(), vec![".jpg".into()]);
        Config { categories: map, quarantine: None }
    }

    #[test]
    fn categorizes_from_config() {
        let entries = vec![
            FileEntry { path: "doc.txt".into(), size_bytes: 100, is_dir: false },
            FileEntry { path: "pic.jpg".into(), size_bytes: 200, is_dir: false },
            FileEntry { path: "weird.unknown".into(), size_bytes: 50, is_dir: false },
        ];

        let config = mock_config();
        let result = analyze_files(&entries, &config);

        assert_eq!(result.total_files, 3);
        assert_eq!(result.by_category.get("Documents").unwrap().file_count, 1);
        assert_eq!(result.by_category.get("Images").unwrap().file_count, 1);
        assert_eq!(result.by_category.get("Others").unwrap().file_count, 1);
    }
}
