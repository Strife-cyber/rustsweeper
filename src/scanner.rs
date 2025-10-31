// src/scanner.rs
// Async-ish recursive directory scanner using rayon for parallelism.
// Read the comments — they walk you through the logic line-by-line.

use std::fs;
use std::path::Path;
use serde::Serialize;
use walkdir::WalkDir;
use rayon::prelude::*;

/// A simple record describing a file or directory we discovered.
/// - `path` is the full path as a String (human-readable).
/// - `size_bytes` is the file size in bytes (0 for directories).
/// - `is_dir` marks whether the path is a directory.
#[derive(Debug, Serialize, Clone)]
pub struct FileEntry {
    pub path: String,
    pub size_bytes: u64,
    pub is_dir: bool,
}

/// Scans `path` recursively and returns a Vec<FileEntry>.
///
/// Key ideas:
/// - `WalkDir` does the filesystem recursion for us (it yields DirEntry objects).
/// - We convert the iterator into a parallel stream with `par_bridge()` so we can
///   perform metadata lookups concurrently (faster on many files).
/// - For each DirEntry we try to get `fs::metadata`. If metadata fails (permission,
///   race deletion, etc.) we skip that entry (`filter_map` + `ok()?`).
///
/// Note: This function is *not* `async` in the Rust `async/.await` sense; instead
/// it uses Rayon for parallel CPU-bound work (metadata lookups). That is commonly
/// good for filesystem scanning tasks.
pub fn scan_dir<P: AsRef<Path>>(path: P) -> Vec<FileEntry> {
    // 1) Construct a WalkDir iterator that walks `path` recursively.
    //    `follow_links(false)` prevents following symbolic links to avoid cycles.
    //    `into_iter()` gives us an iterator of Result<DirEntry, Error>.
    let walker = WalkDir::new(path)
        .follow_links(false)
        .into_iter()
        // 2) `filter_map(|e| e.ok())` converts the iterator of Results into an
        //    iterator of successful DirEntry values, silently dropping errors.
        //    This avoids panics when encountering unreadable dirs.
        .filter_map(|e| e.ok());

    // 3) `par_bridge()` bridges the synchronous iterator into a Rayon parallel iterator.
    //    This allows multiple entries to be processed concurrently on a thread pool.
    //    Useful because `fs::metadata()` can be slow and is a natural candidate for parallelism.
    //
    // 4) `filter_map(|entry| { ... })` is applied per entry:
    //    - We attempt to read metadata for the path.
    //    - If metadata fails, `ok()?` returns None and that entry is skipped.
    //    - If it's a file we record its `len()` (size in bytes); for directories we store 0.
    //
    // 5) Finally we `collect()` all produced `FileEntry` items into a Vec and return it.
    walker
        .par_bridge()
        .filter_map(|entry| {
            // Try to read metadata for this path (may fail if permissions change, etc.)
            // `ok()?` converts the Result into Option and returns None on Err.
            let metadata = fs::metadata(entry.path()).ok()?;

            // If the metadata is for a file, record its byte length.
            // For directories, we set size to 0. (We may later compute
            // folder sizes by summing children — that's a separate step.)
            let size = if metadata.is_file() {
                metadata.len()
            } else {
                0
            };

            // Build and return a FileEntry for this DirEntry.
            Some(FileEntry {
                path: entry.path().display().to_string(),
                size_bytes: size,
                is_dir: metadata.is_dir(),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    // The test module runs only with `cargo test`.
    use super::*;
    use std::io::Write;
    use tempfile::tempdir;
    use std::fs::{self, File};
    use std::path::Path;

    /// Helper: returns file_name as Option<String> for a FileEntry's path
    fn file_name_of(entry: &FileEntry) -> Option<String> {
        Path::new(&entry.path)
            .file_name()
            .and_then(|os| os.to_str().map(|s| s.to_owned()))
    }

    #[test]
    fn scan_dir_basic_detects_files_and_sizes() {
        // 1) Create a temporary directory. It is removed automatically when dropped.
        let tmp = tempdir().expect("failed to create tempdir");
        let root = tmp.path();

        // 2) Create a folder structure:
        //    tmp/
        //      a.txt   (5 bytes)
        //      sub/
        //        b.bin (10 bytes)
        let a_path = root.join("a.txt");
        let subdir = root.join("sub");
        fs::create_dir_all(&subdir).expect("failed to create subdir");
        let b_path = subdir.join("b.bin");

        // 3) Write files with known sizes.
        let mut fa = File::create(&a_path).expect("create a.txt");
        fa.write_all(b"hello").expect("write a.txt (5 bytes)");
        fa.flush().unwrap();

        let mut fb = File::create(&b_path).expect("create b.bin");
        // Write 10 bytes
        fb.write_all(b"0123456789").expect("write b.bin (10 bytes)");
        fb.flush().unwrap();

        // 4) Run the scanner on the temp root directory.
        let entries = scan_dir(root);

        // 5) Quick sanity checks:
        //    - The scanner should have found at least the two files we created.
        //    - It should also report the directories (tmp and sub) with is_dir = true.
        assert!(entries.len() >= 2, "expected at least two entries");

        // 6) Find the entries for a.txt and b.bin and assert sizes match.
        let maybe_a = entries.iter().find(|e| file_name_of(e).as_deref() == Some("a.txt"));
        let maybe_b = entries.iter().find(|e| file_name_of(e).as_deref() == Some("b.bin"));

        assert!(maybe_a.is_some(), "a.txt should be present in scan results");
        assert!(maybe_b.is_some(), "b.bin should be present in scan results");

        let ent_a = maybe_a.unwrap();
        let ent_b = maybe_b.unwrap();

        // a.txt should be 5 bytes, b.bin should be 10 bytes (as written above).
        assert_eq!(ent_a.size_bytes, 5, "a.txt size should be 5 bytes");
        assert_eq!(ent_b.size_bytes, 10, "b.bin size should be 10 bytes");

        // 7) Verify that directories are marked as `is_dir = true` somewhere
        let sub_dir_entry = entries.iter().find(|e| file_name_of(e).as_deref() == Some("sub"));
        assert!(sub_dir_entry.is_some(), "sub directory should appear in results");
        assert!(sub_dir_entry.unwrap().is_dir, "sub entry should be recognized as directory");
    }

    #[test]
    fn scan_dir_skips_deleted_or_unreadable_entries_gracefully() {
        // This test ensures that if a file disappears while scanning (race)
        // we don't panic — scanner should just skip it.
        let tmp = tempdir().expect("tempdir");
        let root = tmp.path();
        let path = root.join("tempfile.txt");
        fs::write(&path, b"abc").expect("write initial file");

        // Delete the file before scanning (emulate race): scanner should simply not find it.
        fs::remove_file(&path).expect("delete file");

        let entries = scan_dir(root);

        // Since we deleted the file before scanning, scanner should not include it.
        assert!(
            entries.iter().all(|e| !e.path.ends_with("tempfile.txt")),
            "deleted file should not appear"
        );
    }
}
