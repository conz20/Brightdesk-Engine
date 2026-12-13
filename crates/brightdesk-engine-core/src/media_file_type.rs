/// Canonical file extensions for known local media and Office document MIME types.
///
/// MIME values are only a classification hint. This mapping does not inspect
/// file bytes and must not be used as a security or content-validation boundary.
///
/// Adapted from ArtCraft v0.41.1 `crates/lib/files/mimetypes/src/mimetype_info/file_extension.rs`.
/// Copyright (c) 2026 ArtCraft Team and the ArtCraft contributors.
/// Brightdesk modifications and licence details are recorded in THIRD_PARTY_NOTICES.md.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Ord, PartialOrd)]
pub enum FileExtension {
    Aac,
    Aiff,
    Avi,
    Bmp,
    Csv,
    Doc,
    Docx,
    Fbx,
    Flac,
    Gif,
    Glb,
    Heic,
    Html,
    Jpg,
    Markdown,
    M4a,
    Mkv,
    Mov,
    Mp3,
    Mp4,
    Obj,
    Odp,
    Ods,
    Odt,
    Ogg,
    Opus,
    Pdf,
    Ply,
    Png,
    Ppt,
    Pptx,
    Rtf,
    Svg,
    Tiff,
    Txt,
    Wav,
    Webm,
    Webp,
    Xls,
    Xlsx,
    Xml,
    Zip,
}

impl FileExtension {
    /// Maps a MIME value to a canonical extension.
    ///
    /// The comparison is ASCII case-insensitive and ignores optional MIME
    /// parameters such as `charset=utf-8`. The caller remains responsible for
    /// checking the actual file content and the format-specific parser result.
    pub fn from_mime_type(mime_type: &str) -> Option<Self> {
        let normalized = mime_type
            .split(';')
            .next()
            .unwrap_or_default()
            .trim()
            .to_ascii_lowercase();

        match normalized.as_str() {
            "audio/aac" => Some(Self::Aac),
            "audio/aiff" | "audio/x-aiff" => Some(Self::Aiff),
            "video/x-msvideo" => Some(Self::Avi),
            "image/bmp" => Some(Self::Bmp),
            "text/csv" => Some(Self::Csv),
            "application/msword" => Some(Self::Doc),
            "application/vnd.openxmlformats-officedocument.wordprocessingml.document" => {
                Some(Self::Docx)
            }
            "model/fbx" | "application/fbx" => Some(Self::Fbx),
            "audio/flac" => Some(Self::Flac),
            "image/gif" => Some(Self::Gif),
            "model/gltf-binary" => Some(Self::Glb),
            "image/heic" => Some(Self::Heic),
            "text/html" => Some(Self::Html),
            "image/jpeg" => Some(Self::Jpg),
            "text/markdown" => Some(Self::Markdown),
            "audio/mp4" => Some(Self::M4a),
            "video/x-matroska" => Some(Self::Mkv),
            "video/quicktime" => Some(Self::Mov),
            "audio/mpeg" => Some(Self::Mp3),
            "video/mp4" => Some(Self::Mp4),
            "model/obj" => Some(Self::Obj),
            "application/vnd.oasis.opendocument.presentation" => Some(Self::Odp),
            "application/vnd.oasis.opendocument.spreadsheet" => Some(Self::Ods),
            "application/vnd.oasis.opendocument.text" => Some(Self::Odt),
            "audio/ogg" => Some(Self::Ogg),
            "audio/opus" => Some(Self::Opus),
            "application/pdf" => Some(Self::Pdf),
            "model/ply" => Some(Self::Ply),
            "image/png" => Some(Self::Png),
            "application/vnd.ms-powerpoint" => Some(Self::Ppt),
            "application/vnd.openxmlformats-officedocument.presentationml.presentation" => {
                Some(Self::Pptx)
            }
            "application/rtf" | "text/rtf" => Some(Self::Rtf),
            "image/svg+xml" => Some(Self::Svg),
            "image/tiff" => Some(Self::Tiff),
            "text/plain" => Some(Self::Txt),
            "audio/wav" | "audio/x-wav" => Some(Self::Wav),
            "video/webm" => Some(Self::Webm),
            "image/webp" => Some(Self::Webp),
            "application/vnd.ms-excel" => Some(Self::Xls),
            "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet" => {
                Some(Self::Xlsx)
            }
            "application/xml" | "text/xml" => Some(Self::Xml),
            "application/zip" | "application/x-zip-compressed" => Some(Self::Zip),
            _ => None,
        }
    }

    /// Returns the canonical MIME type for this extension.
    pub const fn mime_type(self) -> &'static str {
        match self {
            Self::Aac => "audio/aac",
            Self::Aiff => "audio/aiff",
            Self::Avi => "video/x-msvideo",
            Self::Bmp => "image/bmp",
            Self::Csv => "text/csv",
            Self::Doc => "application/msword",
            Self::Docx => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
            Self::Fbx => "model/fbx",
            Self::Flac => "audio/flac",
            Self::Gif => "image/gif",
            Self::Glb => "model/gltf-binary",
            Self::Heic => "image/heic",
            Self::Html => "text/html",
            Self::Jpg => "image/jpeg",
            Self::Markdown => "text/markdown",
            Self::M4a => "audio/mp4",
            Self::Mkv => "video/x-matroska",
            Self::Mov => "video/quicktime",
            Self::Mp3 => "audio/mpeg",
            Self::Mp4 => "video/mp4",
            Self::Obj => "model/obj",
            Self::Odp => "application/vnd.oasis.opendocument.presentation",
            Self::Ods => "application/vnd.oasis.opendocument.spreadsheet",
            Self::Odt => "application/vnd.oasis.opendocument.text",
            Self::Ogg => "audio/ogg",
            Self::Opus => "audio/opus",
            Self::Pdf => "application/pdf",
            Self::Ply => "model/ply",
            Self::Png => "image/png",
            Self::Ppt => "application/vnd.ms-powerpoint",
            Self::Pptx => "application/vnd.openxmlformats-officedocument.presentationml.presentation",
            Self::Rtf => "application/rtf",
            Self::Svg => "image/svg+xml",
            Self::Tiff => "image/tiff",
            Self::Txt => "text/plain",
            Self::Wav => "audio/wav",
            Self::Webm => "video/webm",
            Self::Webp => "image/webp",
            Self::Xls => "application/vnd.ms-excel",
            Self::Xlsx => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
            Self::Xml => "application/xml",
            Self::Zip => "application/zip",
        }
    }

    /// Returns the canonical extension including its leading period.
    pub const fn extension_with_period(self) -> &'static str {
        match self {
            Self::Aac => ".aac",
            Self::Aiff => ".aiff",
            Self::Avi => ".avi",
            Self::Bmp => ".bmp",
            Self::Csv => ".csv",
            Self::Doc => ".doc",
            Self::Docx => ".docx",
            Self::Fbx => ".fbx",
            Self::Flac => ".flac",
            Self::Gif => ".gif",
            Self::Glb => ".glb",
            Self::Heic => ".heic",
            Self::Html => ".html",
            Self::Jpg => ".jpg",
            Self::Markdown => ".md",
            Self::M4a => ".m4a",
            Self::Mkv => ".mkv",
            Self::Mov => ".mov",
            Self::Mp3 => ".mp3",
            Self::Mp4 => ".mp4",
            Self::Obj => ".obj",
            Self::Odp => ".odp",
            Self::Ods => ".ods",
            Self::Odt => ".odt",
            Self::Ogg => ".ogg",
            Self::Opus => ".opus",
            Self::Pdf => ".pdf",
            Self::Ply => ".ply",
            Self::Png => ".png",
            Self::Ppt => ".ppt",
            Self::Pptx => ".pptx",
            Self::Rtf => ".rtf",
            Self::Svg => ".svg",
            Self::Tiff => ".tiff",
            Self::Txt => ".txt",
            Self::Wav => ".wav",
            Self::Webm => ".webm",
            Self::Webp => ".webp",
            Self::Xls => ".xls",
            Self::Xlsx => ".xlsx",
            Self::Xml => ".xml",
            Self::Zip => ".zip",
        }
    }

    /// Returns the canonical extension without its leading period.
    pub const fn extension_without_period(self) -> &'static str {
        match self {
            Self::Aac => "aac",
            Self::Aiff => "aiff",
            Self::Avi => "avi",
            Self::Bmp => "bmp",
            Self::Csv => "csv",
            Self::Doc => "doc",
            Self::Docx => "docx",
            Self::Fbx => "fbx",
            Self::Flac => "flac",
            Self::Gif => "gif",
            Self::Glb => "glb",
            Self::Heic => "heic",
            Self::Html => "html",
            Self::Jpg => "jpg",
            Self::Markdown => "md",
            Self::M4a => "m4a",
            Self::Mkv => "mkv",
            Self::Mov => "mov",
            Self::Mp3 => "mp3",
            Self::Mp4 => "mp4",
            Self::Obj => "obj",
            Self::Odp => "odp",
            Self::Ods => "ods",
            Self::Odt => "odt",
            Self::Ogg => "ogg",
            Self::Opus => "opus",
            Self::Pdf => "pdf",
            Self::Ply => "ply",
            Self::Png => "png",
            Self::Ppt => "ppt",
            Self::Pptx => "pptx",
            Self::Rtf => "rtf",
            Self::Svg => "svg",
            Self::Tiff => "tiff",
            Self::Txt => "txt",
            Self::Wav => "wav",
            Self::Webm => "webm",
            Self::Webp => "webp",
            Self::Xls => "xls",
            Self::Xlsx => "xlsx",
            Self::Xml => "xml",
            Self::Zip => "zip",
        }
    }
}
