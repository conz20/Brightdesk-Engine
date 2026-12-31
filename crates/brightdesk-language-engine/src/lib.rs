//! Brightdesk's shared local spelling and Unicode segmentation engine.
//!
//! Hunspell is linked into this library from the pinned upstream 1.7.6 source.
//! ICU4X supplies compiled Unicode word-break data, including complex scripts.
//! This crate contains no network client, telemetry, updater, or remote service.

use icu_locale_core::LanguageIdentifier;
use icu_segmenter::{
    options::{WordBreakInvariantOptions, WordBreakOptions},
    WordSegmenter,
};
use std::fmt;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

pub const HUNSPELL_VERSION: &str = "1.7.6";
pub const ICU4X_VERSION: &str = "2.4.0";
pub const MAX_AFFIX_BYTES: u64 = 8 * 1024 * 1024;
pub const MAX_DICTIONARY_BYTES: u64 = 60 * 1024 * 1024;
pub const MAX_WORD_BYTES: usize = 512;
pub const MAX_TEXT_BYTES: usize = 200_000;
pub const MAX_SUGGESTIONS: usize = 10;

#[derive(Debug)]
pub enum EngineError {
    InvalidPath(&'static str),
    Io(String),
    HunspellInitialization,
    UnsupportedDictionaryEncoding(String),
    InvalidDictionaryEncoding(&'static str),
    InvalidLocale,
    InputTooLong(&'static str),
    InvalidText,
    NativeFailure(&'static str),
    PoisonedHandle,
}

impl fmt::Display for EngineError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidPath(message) => formatter.write_str(message),
            Self::Io(message) => write!(formatter, "Dictionary file error: {message}"),
            Self::HunspellInitialization => {
                formatter.write_str("Hunspell could not initialise the supplied dictionary.")
            }
            Self::UnsupportedDictionaryEncoding(encoding) => write!(
                formatter,
                "Dictionary encoding {encoding} is not supported at runtime. Brightdesk language packs must be normalised to UTF-8 before approval."
            ),
            Self::InvalidDictionaryEncoding(kind) => write!(
                formatter,
                "The {kind} file is not valid UTF-8. Brightdesk language packs must be normalised to UTF-8 before approval."
            ),
            Self::InvalidLocale => formatter.write_str("The spelling language must be a valid BCP 47 language tag, such as en-AU or fr-FR."),
            Self::InputTooLong(kind) => write!(formatter, "{kind} exceeds Brightdesk's safety limit."),
            Self::InvalidText => formatter.write_str("Text contains an invalid string value."),
            Self::NativeFailure(message) => formatter.write_str(message),
            Self::PoisonedHandle => formatter.write_str("The spelling engine is unavailable after an internal error."),
        }
    }
}

impl std::error::Error for EngineError {}

// All unsafe C-API interaction is isolated here. The rest of the engine uses
// only this safe, owned wrapper and cannot access a raw Hunspell pointer.
mod hunspell_ffi {
    #![allow(unsafe_code)]

    use super::{EngineError, MAX_SUGGESTIONS};
    use std::ffi::{CStr, CString};
    use std::os::raw::{c_char, c_int};
    use std::path::Path;
    use std::ptr::NonNull;

    #[repr(C)]
    struct Hunhandle {
        _private: [u8; 0],
    }

    unsafe extern "C" {
        fn Hunspell_create(aff_path: *const c_char, dic_path: *const c_char) -> *mut Hunhandle;
        fn Hunspell_destroy(handle: *mut Hunhandle);
        fn Hunspell_spell(handle: *mut Hunhandle, word: *const c_char) -> c_int;
        fn Hunspell_suggest(
            handle: *mut Hunhandle,
            suggestions: *mut *mut *mut c_char,
            word: *const c_char,
        ) -> c_int;
        fn Hunspell_free_list(
            handle: *mut Hunhandle,
            suggestions: *mut *mut *mut c_char,
            count: c_int,
        );
        fn Hunspell_get_dic_encoding(handle: *mut Hunhandle) -> *const c_char;
    }

    pub(super) struct HunspellHandle(NonNull<Hunhandle>);

    // Each handle owns independent native state. The public wrapper serialises
    // access through a Mutex before this Send implementation can be used.
    unsafe impl Send for HunspellHandle {}

    impl HunspellHandle {
        pub(super) fn open(aff_path: &Path, dic_path: &Path) -> Result<Self, EngineError> {
            let aff_path = path_as_c_string(aff_path)?;
            let dic_path = path_as_c_string(dic_path)?;
            let raw = unsafe { Hunspell_create(aff_path.as_ptr(), dic_path.as_ptr()) };
            let handle = Self(NonNull::new(raw).ok_or(EngineError::HunspellInitialization)?);

            // The RAII wrapper now owns the pointer. Any validation error below
            // automatically runs Drop and releases the native allocation.
            let encoding_pointer = unsafe { Hunspell_get_dic_encoding(handle.0.as_ptr()) };
            if encoding_pointer.is_null() {
                return Err(EngineError::NativeFailure(
                    "Hunspell did not report the dictionary encoding.",
                ));
            }
            let encoding = unsafe { CStr::from_ptr(encoding_pointer) }
                .to_str()
                .map_err(|_| {
                    EngineError::NativeFailure("Hunspell returned an invalid encoding name.")
                })?;

            if !encoding.eq_ignore_ascii_case("UTF-8") && !encoding.eq_ignore_ascii_case("UTF8") {
                return Err(EngineError::UnsupportedDictionaryEncoding(
                    encoding.to_owned(),
                ));
            }

            Ok(handle)
        }

        pub(super) fn spell_word(&self, word: &str) -> Result<bool, EngineError> {
            let word = CString::new(word).map_err(|_| EngineError::InvalidText)?;
            let result = unsafe { Hunspell_spell(self.0.as_ptr(), word.as_ptr()) };
            Ok(result != 0)
        }

        pub(super) fn suggest(&self, word: &str) -> Result<Vec<String>, EngineError> {
            const MAX_NATIVE_SUGGESTIONS: usize = 256;

            let word = CString::new(word).map_err(|_| EngineError::InvalidText)?;
            let mut list: *mut *mut c_char = std::ptr::null_mut();
            let count = unsafe { Hunspell_suggest(self.0.as_ptr(), &mut list, word.as_ptr()) };

            if count < 0 {
                return Err(EngineError::NativeFailure(
                    "Hunspell returned an invalid suggestion count.",
                ));
            }
            if count > MAX_NATIVE_SUGGESTIONS as c_int {
                if !list.is_null() {
                    unsafe { Hunspell_free_list(self.0.as_ptr(), &mut list, count) };
                }
                return Err(EngineError::NativeFailure(
                    "Hunspell returned an excessive suggestion count.",
                ));
            }
            if count > 0 && list.is_null() {
                return Err(EngineError::NativeFailure(
                    "Hunspell returned a suggestion count without a suggestion list.",
                ));
            }

            let copied = (0..count as usize)
                .take(MAX_SUGGESTIONS)
                .map(|index| {
                    let value = unsafe { *list.add(index) };
                    if value.is_null() {
                        return Err(EngineError::NativeFailure(
                            "Hunspell returned an empty suggestion.",
                        ));
                    }
                    unsafe { CStr::from_ptr(value) }
                        .to_str()
                        .map(str::to_owned)
                        .map_err(|_| {
                            EngineError::NativeFailure("Hunspell returned a non-UTF-8 suggestion.")
                        })
                })
                .collect::<Result<Vec<_>, _>>();

            if count > 0 {
                unsafe { Hunspell_free_list(self.0.as_ptr(), &mut list, count) };
            }
            copied
        }
    }

    fn path_as_c_string(path: &Path) -> Result<CString, EngineError> {
        let value = path.to_str().ok_or(EngineError::InvalidPath(
            "Dictionary path is not representable as UTF-8.",
        ))?;
        CString::new(value).map_err(|_| EngineError::InvalidText)
    }

    impl Drop for HunspellHandle {
        fn drop(&mut self) {
            // This pointer was returned by Hunspell_create and is released once.
            unsafe { Hunspell_destroy(self.0.as_ptr()) };
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WordToken {
    pub start: usize,
    pub end: usize,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpellingIssue {
    pub start: usize,
    pub end: usize,
    pub word: String,
    pub suggestions: Vec<String>,
}

fn word_tokens(
    text: &str,
    boundaries: impl IntoIterator<Item = usize>,
) -> Result<Vec<WordToken>, EngineError> {
    if text.len() > MAX_TEXT_BYTES {
        return Err(EngineError::InputTooLong("Text"));
    }

    let boundaries: Vec<usize> = boundaries.into_iter().collect();
    let mut tokens = Vec::new();

    for pair in boundaries.windows(2) {
        let start = pair[0];
        let end = pair[1];
        if start >= end
            || end > text.len()
            || !text.is_char_boundary(start)
            || !text.is_char_boundary(end)
        {
            return Err(EngineError::NativeFailure(
                "ICU4X returned an invalid text boundary.",
            ));
        }

        let part = &text[start..end];
        if part.chars().any(char::is_alphabetic) {
            tokens.push(WordToken {
                start,
                end,
                text: part.to_owned(),
            });
        }
    }

    Ok(tokens)
}

/// Segments text using ICU4X's best compiled data for complex scripts,
/// without an explicit language hint.
pub fn segment_words(text: &str) -> Result<Vec<WordToken>, EngineError> {
    if text.len() > MAX_TEXT_BYTES {
        return Err(EngineError::InputTooLong("Text"));
    }
    let segmenter = WordSegmenter::new_auto(WordBreakInvariantOptions::default());
    word_tokens(text, segmenter.segment_str(text))
}

/// Segments text using its BCP 47 language tag to improve locale-aware
/// word-boundary selection. Complex-script compiled models remain enabled.
pub fn segment_words_for_locale(text: &str, locale: &str) -> Result<Vec<WordToken>, EngineError> {
    if text.len() > MAX_TEXT_BYTES {
        return Err(EngineError::InputTooLong("Text"));
    }
    let locale =
        LanguageIdentifier::try_from_str(locale).map_err(|_| EngineError::InvalidLocale)?;
    let mut options = WordBreakOptions::default();
    options.content_locale = Some(&locale);
    let segmenter = WordSegmenter::try_new_auto(options).map_err(|_| {
        EngineError::NativeFailure("ICU4X could not create a locale-aware word segmenter.")
    })?;
    word_tokens(text, segmenter.as_borrowed().segment_str(text))
}

fn validate_utf8_reader(
    mut reader: impl Read,
    file_kind: &'static str,
    max_bytes: u64,
) -> Result<(), EngineError> {
    const CHUNK_BYTES: usize = 8 * 1024;

    let mut buffer = [0u8; CHUNK_BYTES];
    let mut pending = Vec::with_capacity(4);
    let mut total_bytes = 0_u64;

    loop {
        let read = match reader.read(&mut buffer) {
            Ok(read) => read,
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(EngineError::Io(error.to_string())),
        };

        if read == 0 {
            return if pending.is_empty() {
                Ok(())
            } else {
                Err(EngineError::InvalidDictionaryEncoding(file_kind))
            };
        }

        total_bytes = total_bytes
            .checked_add(read as u64)
            .ok_or(EngineError::InputTooLong("Dictionary file"))?;
        if total_bytes > max_bytes {
            return Err(EngineError::InputTooLong("Dictionary file"));
        }

        pending.extend_from_slice(&buffer[..read]);
        match std::str::from_utf8(&pending) {
            Ok(_) => pending.clear(),
            Err(error) => {
                if error.error_len().is_some() {
                    return Err(EngineError::InvalidDictionaryEncoding(file_kind));
                }

                // Keep only the incomplete trailing code point so a valid
                // multi-byte sequence can continue in the next read chunk.
                let valid_bytes = error.valid_up_to();
                if valid_bytes > 0 {
                    pending.drain(..valid_bytes);
                }
                if pending.len() > 3 {
                    return Err(EngineError::InvalidDictionaryEncoding(file_kind));
                }
            }
        }
    }
}

fn validate_utf8_dictionary_file(
    path: &Path,
    file_kind: &'static str,
    max_bytes: u64,
) -> Result<(), EngineError> {
    let file = fs::File::open(path).map_err(|error| EngineError::Io(error.to_string()))?;
    validate_utf8_reader(file, file_kind, max_bytes)
}

fn validate_dictionary_file(
    path: &Path,
    expected_extension: &str,
    max_bytes: u64,
) -> Result<PathBuf, EngineError> {
    let metadata =
        fs::symlink_metadata(path).map_err(|error| EngineError::Io(error.to_string()))?;
    if !metadata.file_type().is_file() {
        return Err(EngineError::InvalidPath(
            "Dictionary files must be regular files, not directories or symbolic links.",
        ));
    }
    if metadata.len() == 0 || metadata.len() > max_bytes {
        return Err(EngineError::InvalidPath(
            "Dictionary file is empty or exceeds Brightdesk's size limit.",
        ));
    }
    if path.extension().and_then(|value| value.to_str()) != Some(expected_extension) {
        return Err(EngineError::InvalidPath(
            "Dictionary file extension does not match its expected type.",
        ));
    }
    let canonical = fs::canonicalize(path).map_err(|error| EngineError::Io(error.to_string()))?;
    let file_kind = match expected_extension {
        "aff" => "affix",
        "dic" => "dictionary",
        _ => {
            return Err(EngineError::InvalidPath(
                "Dictionary file extension is unsupported.",
            ))
        }
    };
    validate_utf8_dictionary_file(&canonical, file_kind, max_bytes)?;
    Ok(canonical)
}

/// A locally loaded Hunspell dictionary. Retain one instance per installed
/// language and reuse it for checks rather than reconstructing it per word.
pub struct SpellChecker {
    handle: Mutex<hunspell_ffi::HunspellHandle>,
}

impl SpellChecker {
    /// Opens a previously verified UTF-8 Hunspell affix and word-list pair.
    ///
    /// Language-pack integrity and redistribution approvals must be completed
    /// by the caller before this API is invoked.
    pub fn open(
        aff_path: impl AsRef<Path>,
        dic_path: impl AsRef<Path>,
    ) -> Result<Self, EngineError> {
        let aff_path = validate_dictionary_file(aff_path.as_ref(), "aff", MAX_AFFIX_BYTES)?;
        let dic_path = validate_dictionary_file(dic_path.as_ref(), "dic", MAX_DICTIONARY_BYTES)?;
        if aff_path.parent() != dic_path.parent() {
            return Err(EngineError::InvalidPath(
                "The affix and dictionary files must belong to the same installed language pack.",
            ));
        }

        let handle = hunspell_ffi::HunspellHandle::open(&aff_path, &dic_path)?;
        Ok(Self {
            handle: Mutex::new(handle),
        })
    }

    /// Returns whether one UTF-8 word is accepted by the loaded dictionary.
    pub fn check_word(&self, word: &str) -> Result<bool, EngineError> {
        if word.len() > MAX_WORD_BYTES {
            return Err(EngineError::InputTooLong("Word"));
        }
        if word.is_empty() || word.chars().any(char::is_whitespace) {
            return Err(EngineError::InvalidText);
        }
        let handle = self
            .handle
            .lock()
            .map_err(|_| EngineError::PoisonedHandle)?;
        handle.spell_word(word)
    }

    /// Returns up to ten Hunspell suggestions for one UTF-8 word.
    pub fn suggest(&self, word: &str) -> Result<Vec<String>, EngineError> {
        if word.len() > MAX_WORD_BYTES {
            return Err(EngineError::InputTooLong("Word"));
        }
        if word.is_empty() || word.chars().any(char::is_whitespace) {
            return Err(EngineError::InvalidText);
        }
        let handle = self
            .handle
            .lock()
            .map_err(|_| EngineError::PoisonedHandle)?;
        handle.suggest(word)
    }

    /// Finds misspellings in text with locale-invariant segmentation.
    /// Use check_text_for_locale when the document language is known.
    pub fn check_text(&self, text: &str) -> Result<Vec<SpellingIssue>, EngineError> {
        self.check_tokens(segment_words(text)?)
    }

    /// Finds misspellings using locale-aware segmentation and local Hunspell
    /// spelling rules. The locale must be a valid BCP 47 language identifier.
    pub fn check_text_for_locale(
        &self,
        locale: &str,
        text: &str,
    ) -> Result<Vec<SpellingIssue>, EngineError> {
        self.check_tokens(segment_words_for_locale(text, locale)?)
    }

    fn check_tokens(&self, tokens: Vec<WordToken>) -> Result<Vec<SpellingIssue>, EngineError> {
        let mut issues = Vec::new();

        for token in tokens {
            if !self.check_word(&token.text)? {
                issues.push(SpellingIssue {
                    start: token.start,
                    end: token.end,
                    suggestions: self.suggest(&token.text)?,
                    word: token.text,
                });
            }
        }
        Ok(issues)
    }
}

#[cfg(test)]
mod tests {
    use super::{
        segment_words, segment_words_for_locale, validate_dictionary_file, validate_utf8_reader,
        EngineError, SpellChecker, MAX_AFFIX_BYTES, MAX_DICTIONARY_BYTES, MAX_TEXT_BYTES,
    };
    use std::fs;
    use std::io::Cursor;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn fixture(name: &str) -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests")
            .join("fixtures")
            .join(name)
    }

    #[test]
    fn segments_latin_text_without_punctuation_or_spaces() {
        let tokens = segment_words("Hello, world!").expect("segment text");
        let values: Vec<&str> = tokens.iter().map(|token| token.text.as_str()).collect();
        assert_eq!(values, ["Hello", "world"]);
        assert_eq!(tokens[1].start, 7);
    }

    #[test]
    fn segments_japanese_and_thai_with_compiled_icu_data() {
        let japanese = segment_words("こんにちは世界").expect("segment Japanese");
        let thai = segment_words("ทุกสองสัปดาห์").expect("segment Thai");
        assert!(
            japanese.len() >= 2,
            "Japanese text should be split into word-like spans"
        );
        assert!(
            thai.len() >= 2,
            "Thai text should be split into word-like spans"
        );
    }

    #[test]
    fn applies_bcp47_locale_hints_for_complex_script_segmentation() {
        let japanese = segment_words_for_locale("こんにちは世界", "ja")
            .expect("segment Japanese with a locale hint");
        let thai = segment_words_for_locale("ทุกสองสัปดาห์", "th-TH")
            .expect("segment Thai with a regional locale hint");

        assert_eq!(japanese.len(), 2);
        assert!(thai.len() >= 2);
        assert!(matches!(
            segment_words_for_locale("Hello world", "en_AU"),
            Err(EngineError::InvalidLocale)
        ));
    }

    #[test]
    fn rejects_text_above_the_bounded_input_size() {
        let text = "a".repeat(MAX_TEXT_BYTES + 1);
        assert!(matches!(
            segment_words(&text),
            Err(EngineError::InputTooLong("Text"))
        ));
    }

    #[test]
    fn loads_utf8_dictionary_checks_words_and_returns_suggestions() {
        let checker = SpellChecker::open(fixture("en-test.aff"), fixture("en-test.dic"))
            .expect("open synthetic UTF-8 dictionary");
        assert!(checker.check_word("hello").expect("check hello"));
        assert!(checker.check_word("hellos").expect("check inflected hello"));
        assert!(checker.check_word("café").expect("check accented word"));
        assert!(!checker.check_word("wurld").expect("check misspelling"));
        assert!(!checker
            .suggest("wurld")
            .expect("get suggestions")
            .is_empty());
    }

    #[test]
    fn checks_text_and_reports_utf8_byte_offsets() {
        let checker = SpellChecker::open(fixture("en-test.aff"), fixture("en-test.dic"))
            .expect("open synthetic UTF-8 dictionary");
        let issues = checker
            .check_text_for_locale("en-AU", "café, wurld!")
            .expect("check text in Australian English");
        assert_eq!(issues.len(), 1);
        assert_eq!(issues[0].word, "wurld");
        assert_eq!(issues[0].start, "café, ".len());
        assert_eq!(issues[0].end, "café, wurld".len());
    }

    struct TemporaryDirectory(PathBuf);

    impl TemporaryDirectory {
        fn new() -> Self {
            let unique = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .expect("system clock after Unix epoch")
                .as_nanos();
            let path = std::env::temp_dir().join(format!(
                "brightdesk-language-engine-{}-{unique}",
                std::process::id()
            ));
            fs::create_dir(&path).expect("create isolated test directory");
            Self(path)
        }
    }

    impl Drop for TemporaryDirectory {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn rejects_affix_and_dictionary_files_with_invalid_utf8_bytes() {
        let temporary = TemporaryDirectory::new();
        let cases: [(&str, &str, u64, &str, &[u8]); 2] = [
            (
                "invalid.aff",
                "aff",
                MAX_AFFIX_BYTES,
                "affix",
                b"SET UTF-8\n\xFF",
            ),
            (
                "invalid.dic",
                "dic",
                MAX_DICTIONARY_BYTES,
                "dictionary",
                b"1\nhello\n\xFF",
            ),
        ];

        for (filename, extension, limit, file_kind, bytes) in cases {
            let path = temporary.0.join(filename);
            fs::write(&path, bytes).expect("write invalid UTF-8 fixture");
            assert!(matches!(
                validate_dictionary_file(&path, extension, limit),
                Err(EngineError::InvalidDictionaryEncoding(kind)) if kind == file_kind
            ));
        }
    }

    #[test]
    fn rejects_dictionary_streams_that_grow_beyond_the_size_limit() {
        let result = validate_utf8_reader(Cursor::new(b"four"), "dictionary", 3);

        assert!(matches!(
            result,
            Err(EngineError::InputTooLong("Dictionary file"))
        ));
    }

    #[test]
    fn accepts_valid_utf8_sequences_split_across_validation_chunks() {
        let temporary = TemporaryDirectory::new();
        let path = temporary.0.join("boundary.dic");
        let mut bytes = vec![b'a'; 8_191];
        bytes.extend_from_slice("é".as_bytes());
        fs::write(&path, bytes).expect("write UTF-8 boundary fixture");

        assert!(validate_dictionary_file(&path, "dic", MAX_DICTIONARY_BYTES).is_ok());
    }

    #[test]
    fn rejects_truncated_utf8_sequences_at_end_of_dictionary_file() {
        let temporary = TemporaryDirectory::new();
        let path = temporary.0.join("truncated.dic");
        fs::write(&path, b"1\nhello\n\xC3").expect("write truncated UTF-8 fixture");

        assert!(matches!(
            validate_dictionary_file(&path, "dic", MAX_DICTIONARY_BYTES),
            Err(EngineError::InvalidDictionaryEncoding("dictionary"))
        ));
    }
    #[cfg(windows)]
    #[test]
    fn loads_dictionary_from_a_unicode_windows_path() {
        let temporary = TemporaryDirectory::new();
        let dictionary_directory = temporary.0.join("Brightdesk-élève-日本語-📚");
        fs::create_dir(&dictionary_directory).expect("create Unicode dictionary directory");

        let aff_path = dictionary_directory.join("en-test.aff");
        let dic_path = dictionary_directory.join("en-test.dic");
        fs::copy(fixture("en-test.aff"), &aff_path).expect("copy affix fixture");
        fs::copy(fixture("en-test.dic"), &dic_path).expect("copy dictionary fixture");

        let canonical_aff_path =
            fs::canonicalize(&aff_path).expect("canonicalise Unicode Windows dictionary path");
        assert!(
            canonical_aff_path.to_string_lossy().starts_with(r"\\?\"),
            "Windows canonical paths should retain the extended-length prefix for Hunspell's UTF-8 path opener"
        );

        let checker = SpellChecker::open(&aff_path, &dic_path)
            .expect("open dictionary from a non-ASCII Windows directory");
        assert!(checker.check_word("hello").expect("check hello"));
        assert!(checker.check_word("hellos").expect("check inflected hello"));
    }

    #[test]
    fn segments_words_across_major_world_writing_systems_with_locale_hints() {
        // These samples exercise Unicode word-boundary handling, not the
        // availability or legal approval of a spelling dictionary for each
        // locale. Dictionary support is qualified separately per language pack.
        let samples = [
            ("ar", "مرحبا بالعالم"),
            ("he", "שלום עולם"),
            ("hi-IN", "नमस्ते दुनिया"),
            ("bn-BD", "হ্যালো বিশ্ব"),
            ("ta-IN", "வணக்கம் உலகம்"),
            ("el-GR", "Γειά σου κόσμε"),
            ("ru-RU", "Привет мир"),
            ("zh-Hans", "你好世界"),
            ("ja-JP", "こんにちは世界"),
            ("ko-KR", "안녕하세요 세계"),
            ("th-TH", "สวัสดีชาวโลก"),
            ("vi-VN", "Xin chào thế giới"),
            ("am-ET", "ሰላም ዓለም"),
        ];

        for (locale, sample) in samples {
            let tokens = segment_words_for_locale(sample, locale)
                .unwrap_or_else(|error| panic!("segment {locale} sample: {error}"));
            assert!(
                !tokens.is_empty(),
                "expected at least one word-like span for {locale}"
            );

            for token in tokens {
                assert!(token.start < token.end, "empty token for {locale}");
                assert!(sample.is_char_boundary(token.start));
                assert!(sample.is_char_boundary(token.end));
                assert_eq!(&sample[token.start..token.end], token.text);
            }
        }
    }
}
