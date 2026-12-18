# Brightdesk Engine third-party notices

## Hunspell 1.7.6

- Project: Hunspell
- Upstream: https://github.com/hunspell/hunspell
- Upstream release: v1.7.6 (published 26 October 2026).
- Pinned source commit: `15faca15532b34db3106d50f162e5edc2503d6d6`
- Source submodule: `vendor/hunspell`
- Upstream licence declaration: MPL 1.1, GPL 2.0 or later, or LGPL 2.1 or later.
- Copyright and contributor notices: retained in the upstream source files and `vendor/hunspell/license.hunspell`.
- Full licence text: retained in `vendor/hunspell/COPYING.MPL`, `vendor/hunspell/COPYING`, and the source repository.

Brightdesk is evaluating distribution under the MPL 1.1 option. This is not a completed legal clearance or a statement that the current binaries may be distributed. Before any customer release, the release package must preserve the relevant licence text and notices and meet all applicable source-code availability obligations for the covered Hunspell files. The exact source revision and any Brightdesk modifications must be recorded.

No Hunspell source files have been copied into Brightdesk's own implementation or relicensed under the Brightdesk MIT licence. The source is compiled from the pinned upstream submodule.

## ICU4X 2.4.0

- Project: ICU4X
- Crates: `icu_segmenter` and `icu_locale_core`
- Versions: `2.4.0` for both.
- Upstream: https://github.com/unicode-org/icu4x
- Version: `2.4.0`
- Licence: Unicode-3.0 (see the crate's packaged licence and upstream repository notices).
- Purpose: compiled Unicode and complex-script word segmentation.

The exact transitive crate licence inventory must be generated from the checked-in Cargo lockfile and reviewed before distribution. The Cargo lockfile for this workspace has not yet been generated.

## Rust C/C++ build helper

- Crate: `cc`
- Version: `1.11.1`
- Upstream: https://github.com/rust-lang/cc-rs
- Licence: MIT OR Apache-2.0.

The exact transitive crate licence inventory must be generated from the checked-in Cargo lockfile and reviewed before distribution.

## ArtCraft-derived MIME-to-extension mapping

- Source project: ArtCraft (Storytold), tag `artcraft-v0.41.1`, commit `07ebde1454d4bc99f0d9add90618fb4d871f6b1d`.
- Source file: `crates/lib/files/mimetypes/src/mimetype_info/file_extension.rs` (source blob `2aa1825d864372ac09e1c6dd714c1e8195b45a0c`).
- Brightdesk file: `crates/brightdesk-engine-core/src/media_file_type.rs`.
- The Brightdesk module is adapted and extended with common Microsoft Office/OpenDocument, PDF, CSV and text document MIME mappings, and case/parameter normalisation.
- ArtCraft source code is dual-licensed MIT OR Apache-2.0. Brightdesk uses the MIT option for this adaptation; the complete original MIT notice is retained in `licenses/artcraft-MIT.txt`.
- ArtCraft's names, logos, account flows, provider APIs and remote services are not included.

The helper maps a caller-supplied MIME type to a canonical extension. It does not sniff file bytes, validate file contents or prove that an extension is safe. Callers must use a separately verified local content-identification/decoding path and must not treat this mapping as a security boundary.

## Release status

This notice records the current upstream dependencies and their intended use. It does not constitute legal advice or production approval. No third-party language dictionary files are included in this commit. Dictionary packs remain individually blocked until their source, redistribution rights, attribution and engine compatibility have been approved.


## Adapted local filesystem helpers

- Source release: `storytold/artcraft`, tag `artcraft-v0.41.1`, commit `07ebde1454d4bc99f0d9add90618fb4d871f6b1d`.
- Source files reviewed:
  - `crates/lib/files/filesys/src/file_exists.rs`
  - `crates/lib/files/filesys/src/directory_exists.rs`
  - `crates/lib/files/filesys/src/file_size.rs`
  - `crates/lib/files/filesys/src/path_to_string.rs`
  - `crates/lib/files/filesys/src/read_to_trimmed_string.rs`
- Brightdesk adaptation: `crates/brightdesk-engine-core/src/local_files.rs`.
- Licence option selected: MIT; full notice already retained in `licenses/artcraft-MIT.txt`.

The Brightdesk module provides regular-file and directory checks, regular-file byte size, bounded UTF-8 text reads and plain path formatting. It has been tightened to reject symlink file types and cap text reads at 64 MiB. It deliberately does not copy the upstream cross-device rename or best-effort deletion helpers, because their overwrite, copy/delete and swallowed-error semantics require separate product-specific safety decisions.

The bounded reader's metadata check does not remove every possible filesystem race. Product callers must resolve files through their trusted local file service and must not treat this helper as a sandbox or archive-extraction boundary. No provider, account, cookie, network or branded user-interface code is included.


## Craft Sheet primitives from craft-libs

- Project: Craft App Libraries (storytold/craft-libs).
- Upstream: https://github.com/storytold/craft-libs
- Pinned source commit: 709531f89e16255c32fa5db2ebcf222e29f9d75b (18 December 2026).
- Upstream source paths: crates/sheet/src/lib.rs, a1.rs, style.rs, tables.rs, and value.rs.
- Brightdesk paths: crates/brightdesk-engine-core/src/spreadsheet/.
- Scope copied: A1 cell references and ranges, sheet-name quoting, cell values and error values, visibility, formatting enums, Excel built-in number formats and indexed palette.
- Upstream licence: MIT OR Apache-2.0. Both complete licence texts are retained in licenses/craft-libs/LICENSE-MIT and licenses/craft-libs/LICENSE-APACHE.
- This subset has no runtime or network dependencies. It does not include a workbook reader/writer, formula evaluator, PDF functionality, cloud/account features, telemetry or AI integrations.


## Craft CSV primitives from craft-libs

- Project: Craft App Libraries (storytold/craft-libs).
- Upstream: https://github.com/storytold/craft-libs
- Pinned source commit: 709531f89e16255c32fa5db2ebcf222e29f9d75b (18 December 2026).
- Upstream source paths: crates/csv/src/lib.rs and decode.rs.
- Brightdesk paths: crates/brightdesk-engine-core/src/csv/.
- Scope copied: BOM-aware UTF-8/UTF-16 and Windows-1252/1256 text decoding, delimiter sniffing, bounded field-count record parsing, record collection, and CSV field quoting.
- Upstream licence: MIT OR Apache-2.0. Both complete licence texts are retained in licenses/craft-libs/LICENSE-MIT and licenses/craft-libs/LICENSE-APACHE.
- The parser was adapted to use standard-library byte scans rather than add the upstream memchr dependency. No runtime or network dependency was added.
- The upstream SYLK reader was not copied because it introduces a separate error dependency and format-specific surface; this integration adds CSV/TSV primitives only.
