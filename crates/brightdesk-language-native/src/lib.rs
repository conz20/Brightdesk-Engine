//! Node-API adapter for the Brightdesk local spelling engine.
//!
//! JavaScript receives only local spellcheck operations. This module has no
//! network capability and does not accept remote text-processing requests.

use brightdesk_language_engine::{
    EngineError, SpellChecker as RustSpellChecker, HUNSPELL_VERSION, ICU4X_VERSION,
};
use napi_derive::napi;

fn to_napi_error(error: EngineError) -> napi::Error {
    napi::Error::from_reason(error.to_string())
}

#[napi(object)]
pub struct LanguageEngineInfo {
    pub name: String,
    pub hunspell_version: String,
    #[napi(js_name = "icu4xVersion")]
    pub icu4x_version: String,
    pub network_access: bool,
    pub local_processing: bool,
}

#[napi(object)]
pub struct SpellingIssue {
    pub start: u32,
    pub end: u32,
    pub word: String,
    pub suggestions: Vec<String>,
}

#[napi]
pub struct NativeSpellChecker {
    inner: RustSpellChecker,
}

#[napi]
impl NativeSpellChecker {
    /// Opens one already-installed and pack-verified UTF-8 dictionary pair.
    #[napi(constructor)]
    pub fn new(aff_path: String, dic_path: String) -> napi::Result<Self> {
        let inner = RustSpellChecker::open(aff_path, dic_path).map_err(to_napi_error)?;
        Ok(Self { inner })
    }

    /// Checks one UTF-8 word locally.
    #[napi]
    pub fn check_word(&self, word: String) -> napi::Result<bool> {
        self.inner.check_word(&word).map_err(to_napi_error)
    }

    /// Returns up to ten suggestions for a misspelled UTF-8 word.
    #[napi]
    pub fn suggest(&self, word: String) -> napi::Result<Vec<String>> {
        self.inner.suggest(&word).map_err(to_napi_error)
    }

    /// Checks text locally using the selected BCP 47 language and returns byte offsets.
    #[napi]
    pub fn check_text(&self, locale: String, text: String) -> napi::Result<Vec<SpellingIssue>> {
        self.inner
            .check_text_for_locale(&locale, &text)
            .map_err(to_napi_error)?
            .into_iter()
            .map(|issue| {
                Ok(SpellingIssue {
                    start: u32::try_from(issue.start).map_err(|_| {
                        napi::Error::from_reason(
                            "Spelling issue start offset exceeds the API limit.",
                        )
                    })?,
                    end: u32::try_from(issue.end).map_err(|_| {
                        napi::Error::from_reason("Spelling issue end offset exceeds the API limit.")
                    })?,
                    word: issue.word,
                    suggestions: issue.suggestions,
                })
            })
            .collect()
    }
}

/// Returns static engine metadata. It does not initialise a dictionary.
#[napi(js_name = "engineInfo")]
pub fn engine_info() -> LanguageEngineInfo {
    LanguageEngineInfo {
        name: "Brightdesk Shared Language Engine".to_owned(),
        hunspell_version: HUNSPELL_VERSION.to_owned(),
        icu4x_version: ICU4X_VERSION.to_owned(),
        network_access: false,
        local_processing: true,
    }
}
