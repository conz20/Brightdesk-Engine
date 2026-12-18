// SPDX-License-Identifier: MIT
// Adapted from general filesystem helpers in a dual-licensed upstream Rust
// application release. Copyright attribution and the selected MIT licence
// are retained in THIRD_PARTY_NOTICES.md and licenses/artcraft-MIT.txt.
//
// Brightdesk-specific changes: reject symlinks, return explicit I/O results,
// and bound text reads. This module does not provide archive extraction or
// guarantee protection against filesystem races after path validation.

use std::fs;
use std::io::{self, Read};
use std::path::Path;

/// Maximum text size accepted by [`read_text_limited`].
pub const MAX_LOCAL_TEXT_READ_BYTES: u64 = 64 * 1024 * 1024;

/// Returns true only when `path` currently refers to a regular, non-symlink file.
/// A missing path returns `Ok(false)`; other metadata errors are preserved.
pub fn is_regular_file<P: AsRef<Path>>(path: P) -> io::Result<bool> {
    match fs::symlink_metadata(path.as_ref()) {
        Ok(metadata) => Ok(metadata.file_type().is_file()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error),
    }
}

/// Returns true only when `path` currently refers to a non-symlink directory.
/// A missing path returns `Ok(false)`; other metadata errors are preserved.
pub fn is_directory<P: AsRef<Path>>(path: P) -> io::Result<bool> {
    match fs::symlink_metadata(path.as_ref()) {
        Ok(metadata) => Ok(metadata.file_type().is_dir()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error),
    }
}

/// Returns the byte length of a regular, non-symlink file.
/// Directories, symlinks and other file types return `InvalidInput`.
pub fn file_size_bytes<P: AsRef<Path>>(path: P) -> io::Result<u64> {
    let metadata = fs::symlink_metadata(path.as_ref())?;
    if !metadata.file_type().is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "path is not a regular file",
        ));
    }
    Ok(metadata.len())
}

/// Reads UTF-8 text from a regular local file without reading beyond `max_bytes`.
///
/// The caller must supply a limit no greater than `MAX_LOCAL_TEXT_READ_BYTES`.
/// The function checks the file type and current size before opening, then reads
/// at most one byte beyond the limit to detect a file that grew during the read.
/// Callers should still resolve paths through their product-owned file service;
/// lexical checks alone cannot eliminate filesystem races.
pub fn read_text_limited<P: AsRef<Path>>(path: P, max_bytes: u64) -> io::Result<String> {
    if max_bytes > MAX_LOCAL_TEXT_READ_BYTES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "requested text limit exceeds MAX_LOCAL_TEXT_READ_BYTES",
        ));
    }

    let path = path.as_ref();
    let metadata = fs::symlink_metadata(path)?;
    if !metadata.file_type().is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "path is not a regular file",
        ));
    }
    if metadata.len() > max_bytes {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "file exceeds the requested text size limit",
        ));
    }

    let file = fs::File::open(path)?;
    let capacity = metadata.len().min(max_bytes).min(64 * 1024) as usize;
    let mut bytes = Vec::with_capacity(capacity);
    file.take(max_bytes.saturating_add(1))
        .read_to_end(&mut bytes)?;
    if bytes.len() as u64 > max_bytes {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "file grew beyond the requested text size limit while being read",
        ));
    }

    String::from_utf8(bytes)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "file is not valid UTF-8 text"))
}

/// Formats a path for local display or diagnostics without adding quotes.
/// Do not place this value in portable documents, telemetry or network payloads.
pub fn display_path<P: AsRef<Path>>(path: P) -> String {
    path.as_ref().display().to_string()
}

#[cfg(test)]
mod tests {
    use super::{
        display_path, file_size_bytes, is_directory, is_regular_file, read_text_limited,
        MAX_LOCAL_TEXT_READ_BYTES,
    };
    use std::fs;
    use std::io;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT_TEMP_ID: AtomicU64 = AtomicU64::new(0);

    struct TempDir(PathBuf);

    impl TempDir {
        fn new() -> Self {
            let id = NEXT_TEMP_ID.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!(
                "brightdesk-engine-local-files-{}-{id}",
                std::process::id()
            ));
            fs::create_dir_all(&path).expect("temporary test directory should be created");
            Self(path)
        }

        fn path(&self) -> &PathBuf {
            &self.0
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn regular_file_and_directory_checks_distinguish_missing_paths() {
        let temp = TempDir::new();
        let file = temp.path().join("sample.txt");
        fs::write(&file, b"hello").expect("sample file should be written");

        assert!(is_regular_file(&file).expect("metadata should be readable"));
        assert!(!is_directory(&file).expect("metadata should be readable"));
        assert!(is_directory(temp.path()).expect("metadata should be readable"));
        assert!(!is_regular_file(temp.path()).expect("metadata should be readable"));
        assert!(!is_regular_file(temp.path().join("missing")).expect("missing path is false"));
        assert!(!is_directory(temp.path().join("missing")).expect("missing path is false"));
    }

    #[test]
    fn file_size_returns_length_and_rejects_directories() {
        let temp = TempDir::new();
        let file = temp.path().join("sample.txt");
        fs::write(&file, b"brightdesk").expect("sample file should be written");

        assert_eq!(file_size_bytes(&file).expect("regular file size"), 10);
        assert_eq!(
            file_size_bytes(temp.path()).unwrap_err().kind(),
            io::ErrorKind::InvalidInput
        );
    }

    #[test]
    fn bounded_text_read_accepts_utf8_and_rejects_oversized_or_binary_input() {
        let temp = TempDir::new();
        let text_file = temp.path().join("notes.txt");
        fs::write(&text_file, "Brightdesk notes").expect("text file should be written");
        assert_eq!(
            read_text_limited(&text_file, 32).expect("text should be read"),
            "Brightdesk notes"
        );
        assert_eq!(
            read_text_limited(&text_file, 4).unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
        assert_eq!(
            read_text_limited(&text_file, MAX_LOCAL_TEXT_READ_BYTES + 1)
                .unwrap_err()
                .kind(),
            io::ErrorKind::InvalidInput
        );

        let binary_file = temp.path().join("binary.dat");
        fs::write(&binary_file, [0xff, 0xfe]).expect("binary file should be written");
        assert_eq!(
            read_text_limited(&binary_file, 8).unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
    }

    #[test]
    fn display_path_returns_a_plain_path_string() {
        let temp = TempDir::new();
        let path = temp.path().join("document.txt");
        assert_eq!(display_path(&path), path.display().to_string());
    }

    #[cfg(unix)]
    #[test]
    fn symlink_is_not_treated_as_a_regular_file_or_directory() {
        use std::os::unix::fs::symlink;
        let temp = TempDir::new();
        let file = temp.path().join("target.txt");
        let link = temp.path().join("link.txt");
        fs::write(&file, b"safe").expect("target file should be written");
        symlink(&file, &link).expect("symlink should be created");

        assert!(!is_regular_file(&link).expect("symlink metadata should be readable"));
        assert_eq!(
            file_size_bytes(&link).unwrap_err().kind(),
            io::ErrorKind::InvalidInput
        );
        assert_eq!(
            read_text_limited(&link, 10).unwrap_err().kind(),
            io::ErrorKind::InvalidInput
        );
    }
}
