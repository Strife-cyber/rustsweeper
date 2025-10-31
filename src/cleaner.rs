// Safe deletion and rollback system

use std::fs;
use std::path::Path;
use crate::config::Config;
use crate::scanner::FileEntry;

/// Cleans files or directories safely.
/// - `entries`: files to delete
/// - `dry_run`: only print actions
/// - `should_quarantine`: move files to quarantine if configured
pub fn clean_files(entries: &[FileEntry], dry_run: bool, should_quarantine: bool, config: &Config) {
    for entry in entries {
        if dry_run {
            println!("Would delete {}", entry.path);
            continue;
        }

        // Try to quarantine first if enabled
        if should_quarantine {
            if let Some(q) = config.quarantine_path() {
                if move_to_quarantine(entry, q) {
                    continue; // Skip actual deletion
                }
            }
        }

        // Actual deletion
        let result = if entry.is_dir {
            fs::remove_dir_all(&entry.path)
        } else {
            fs::remove_file(&entry.path)
        };

        match result {
            Ok(_) => println!("Deleted {}", entry.path),
            Err(e) => eprintln!("Failed to delete {}: {}", entry.path, e),
        }
    }
}

/// Moves a file or directory to the quarantine folder.
/// Returns true if successful, false otherwise.
fn move_to_quarantine(entry: &FileEntry, quarantine: &Path) -> bool {
    let src_path = Path::new(&entry.path);
    if !src_path.exists() {
        eprintln!("File or directory does not exist: {}", entry.path);
        return false;
    }

    // Build destination path in quarantine
    let dest_path = quarantine.join(src_path.file_name().unwrap_or_else(|| std::ffi::OsStr::new("unknown")));

    if let Err(e) = fs::create_dir_all(quarantine) {
        eprintln!("Failed to create quarantine folder: {}", e);
        return false;
    }

    match fs::rename(src_path, &dest_path) {
        Ok(_) => {
            println!("Moved {} to quarantine", entry.path);
            true
        }
        Err(e) => {
            eprintln!("Failed to move {} to quarantine: {}", entry.path, e);
            false
        }
    }
}


#[cfg(test)]
mod tests {
    use std::fs;
    use super::*;
    use tempfile::tempdir;
    use std::path::PathBuf;
    use crate::config::Config;
    use std::collections::HashMap;

    fn mock_config(quarantine_path: Option<PathBuf>) -> Config {
        Config {
            quarantine: quarantine_path,
            categories: HashMap::new(), // categories not needed for these tests
        }
    }

    #[test]
    fn test_clean_files_dry_run_and_actual() {
        let tmp = tempdir().unwrap();
        let file_path = tmp.path().join("file.txt");
        fs::write(&file_path, b"test").unwrap();

        let entry = FileEntry {
            path: file_path.to_string_lossy().to_string(),
            size_bytes: 4,
            is_dir: false
        };
        let entries = vec![entry.clone()];

        let config = mock_config(None);

        // Dry run should not delete the file
        clean_files(&entries, true, false, &config);
        assert!(file_path.exists());

        // Actual deletion
        clean_files(&entries, false, false, &config);
        assert!(!file_path.exists());
    }

    #[test]
    fn test_clean_files_quarantine() {
        let tmp = tempdir().unwrap();
        let file_path = tmp.path().join("file.txt");
        fs::write(&file_path, b"test").unwrap();

        let quarantine_dir = tmp.path().join("quarantine");
        let config = mock_config(Some(quarantine_dir.clone()));

        let entry = FileEntry {
            path: file_path.to_string_lossy().to_string(),
            size_bytes: 4,
            is_dir: false
        };
        let entries = vec![entry.clone()];

        clean_files(&entries, false, true, &config);

        // Original file should be gone
        assert!(!file_path.exists());
        // Quarantine should contain the file
        assert!(quarantine_dir.join("file.txt").exists());
    }
}
