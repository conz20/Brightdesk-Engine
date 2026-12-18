//! Platform-neutral safety primitives shared by Brightdesk desktop products.
//!
//! These checks validate path syntax only. Callers extracting files must also use
//! a symlink-safe destination strategy and must not trust archive metadata alone.

use std::error::Error;
use std::fmt;

pub const MAX_RESOURCE_PATH_BYTES: usize = 1_024;
pub const MAX_RESOURCE_SEGMENT_BYTES: usize = 255;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResourcePathError {
    Empty,
    TooLong,
    Absolute,
    EmptySegment,
    DotSegment,
    SegmentTooLong,
    InvalidCharacter,
    TrailingDotOrSpace,
    ReservedDeviceName,
}

impl fmt::Display for ResourcePathError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::Empty => "resource path must not be empty",
            Self::TooLong => "resource path exceeds the 1024-byte limit",
            Self::Absolute => "resource path must be relative",
            Self::EmptySegment => "resource path must not contain empty segments",
            Self::DotSegment => "resource path must not contain '.' or '..' segments",
            Self::SegmentTooLong => "resource path segment exceeds the 255-byte limit",
            Self::InvalidCharacter => {
                "resource path contains a character not portable across supported platforms"
            }
            Self::TrailingDotOrSpace => "resource path segments must not end with a dot or space",
            Self::ReservedDeviceName => "resource path contains a reserved Windows device name",
        };
        formatter.write_str(message)
    }
}

impl Error for ResourcePathError {}

fn is_reserved_windows_device_name(segment: &str) -> bool {
    let stem = segment
        .split('.')
        .next()
        .unwrap_or(segment)
        .trim_end_matches([' ', '.'])
        .to_ascii_uppercase();

    matches!(
        stem.as_str(),
        "CON"
            | "PRN"
            | "AUX"
            | "NUL"
            | "CONIN$"
            | "CONOUT$"
            | "CLOCK$"
            | "COM¹"
            | "COM²"
            | "COM³"
            | "LPT¹"
            | "LPT²"
            | "LPT³"
    ) || ["COM", "LPT"]
        .iter()
        .any(|prefix| (1..=9).any(|number| stem == format!("{prefix}{number}")))
}

/// Validates a portable, relative file path from a Brightdesk resource manifest.
///
/// Accepted separators are forward slashes. This performs lexical validation
/// only; it does not resolve symlinks or prove that a later filesystem write is
/// contained beneath a destination directory.
pub fn validate_relative_resource_path(path: &str) -> Result<(), ResourcePathError> {
    if path.is_empty() {
        return Err(ResourcePathError::Empty);
    }
    if path.len() > MAX_RESOURCE_PATH_BYTES {
        return Err(ResourcePathError::TooLong);
    }
    if path.starts_with('/') {
        return Err(ResourcePathError::Absolute);
    }

    if path.chars().any(|character| {
        character == '\\\\'
            || character == '\\0'
            || character.is_control()
            || matches!(character, '<' | '>' | ':' | '\"' | '|' | '?' | '*')
    }) {
        return Err(ResourcePathError::InvalidCharacter);
    }

    for segment in path.split('/') {
        if segment.is_empty() {
            return Err(ResourcePathError::EmptySegment);
        }
        if segment == "." || segment == ".." {
            return Err(ResourcePathError::DotSegment);
        }
        if segment.len() > MAX_RESOURCE_SEGMENT_BYTES {
            return Err(ResourcePathError::SegmentTooLong);
        }
        if segment.ends_with('.') || segment.ends_with(' ') {
            return Err(ResourcePathError::TrailingDotOrSpace);
        }
        if is_reserved_windows_device_name(segment) {
            return Err(ResourcePathError::ReservedDeviceName);
        }
    }

    Ok(())
}

pub mod media_file_type;

pub mod local_files;

/// Spreadsheet references, values and formatting shared by Brightdesk products.
#[rustfmt::skip]
pub mod spreadsheet;

/// Local delimited-text decoding, parsing and quoting primitives.
#[rustfmt::skip]
pub mod csv;
