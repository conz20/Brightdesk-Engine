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

The workspace `Cargo.lock` is committed and contains 67 package entries at the reviewed main-branch revision. The complete transitive licence inventory has not yet been generated or reviewed. Before distribution, produce a package-by-package inventory from the locked graph, including platform-specific, build-time and procedural-macro packages; retain each package's exact licence evidence and notices; and verify redistribution obligations.

## Rust C/C++ build helper

- Crate: `cc`
- Version: `1.11.1`
- Upstream: https://github.com/rust-lang/cc-rs
- Licence: MIT OR Apache-2.0.

The committed lockfile is not a substitute for package-by-package licence review. Include all locked transitive and target-specific dependencies in the distribution inventory.

## Release status

This notice records the current upstream dependencies and their intended use. It does not constitute legal advice or production approval. No third-party language dictionary files are included in this commit. Dictionary packs remain individually blocked until their source, redistribution rights, attribution and engine compatibility have been approved.
