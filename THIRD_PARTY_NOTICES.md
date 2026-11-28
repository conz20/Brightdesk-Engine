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

The checked-in `Cargo.lock` on `main` (reviewed 28 November 2026; lockfile format 4; 67 package records; blob `8f2a3dce97700aa3a43f1c4140fe91c8878b52bf`) is the current dependency-resolution record. The complete package-by-package transitive licence inventory has not yet been generated or reviewed. Before distribution, derive an inventory from this exact locked graph, including target-specific, build-time and procedural-macro packages; record each exact version, source, licence expression and licence evidence; retain required notices; and review redistribution obligations. The dependency examples in this file are not an exhaustive inventory.

## Rust C/C++ build helper

- Crate: `cc`
- Version: `1.11.1`
- Upstream: https://github.com/rust-lang/cc-rs
- Licence: MIT OR Apache-2.0.

Include `cc` and every other locked transitive, target-specific and build-time package in the package-by-package licence inventory described above. A direct-dependency list is not an exhaustive notice.

## Release status

This notice records known upstream dependencies and their intended use. It does not constitute legal advice, a complete transitive inventory or production approval. The Cargo workspace metadata declares MIT for Brightdesk-owned crates, but the repository currently has no root `LICENSE` file; confirm the intended licence scope and provide owner-approved complete licence text before external publication or crate distribution. No third-party language dictionary files are included in this commit. Dictionary packs remain individually blocked until their exact source, redistribution rights, attribution and engine compatibility have been approved.
