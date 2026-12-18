# Craft Libraries Review and Brightdesk Integration Map

**Reviewed:** 2026-12-18  
**Upstream:** https://github.com/storytold/craft-libs  
**Reviewed upstream commit:** 524911287259e875484cfe4debb8f7c0f86c6c24  
**Brightdesk repository:** Brightdesk-Engine

## Decision

No additional repository is required. Keep shared, product-neutral Rust primitives in Brightdesk-Engine or Brightdesk-Common-Libs according to language/runtime. Keep format adapters and product-specific document models in their owning product repositories. Do not create a second generic engine or copy the upstream monorepo wholesale.

The reviewed upstream tree contains 265 Rust crates. A crate being present upstream is not evidence that Brightdesk needs it. Only import a crate after its format or capability is required by a Brightdesk product, its licence and transitive dependencies are reviewed, and the owning product has a concrete integration point and tests.

## Already present in Brightdesk

| Brightdesk area | Existing implementation / decision |
| --- | --- |
| Brightdesk-Engine | Platform-neutral safety primitives, bounded local-file helpers, media type identification, spreadsheet reference/value/style/table foundations, and bounded CSV/TSV decoding/parsing. The CSV and spreadsheet foundations are Brightdesk-owned adaptations; do not add a second copy of craft-csv or craft-sheet without a demonstrated missing capability. |
| Brightdesk-Decks | Has a local, attributed snapshot of six craft-libs crates: cfb, drawingml, opc, pptx, xml and zip. Its adapter pins its upstream DeckCraft source and patches these crates to the local snapshot. Update only through a source-hash/provenance review and Decks tests. |
| Brightdesk-Pages | Uses its WordCraft source integration and Brightdesk document-engine adapter. Keep DOCX/Word behavior in Pages unless a specific neutral parser/writer is missing and the WordCraft licence/provenance review supports reuse. |
| Brightdesk-Sheets | Has its GridCraft source tree and product-side spreadsheet dependencies. Reuse Brightdesk-Engine's neutral cell/reference/value foundations through an explicit adapter; do not replace GridCraft's calculation engine with an unreviewed upstream sheet crate. |
| Brightdesk-Notes | Has its NoteCraft/OneNote import/export code and attributed reader sources. Keep notebook semantics in Notes. |
| Brightdesk-Common-Libs | Owns shared JavaScript/browser utilities. Do not duplicate those in Rust merely to mirror upstream crate names. |

## Candidate review queue

These are candidates for a later, separately tested integration—not approvals to copy them wholesale:

- **craft-atomic:** consider for shared durable local document writes only after checking its platform-specific behavior against Brightdesk's existing storage contracts, symlink/race guarantees, crash recovery, and tests on Windows, macOS and Linux.
- **craft-platform / craft-dialogs / craft-quit:** consider only if a Brightdesk native UI repository adopts the same egui/rfd/portal/objc2 stack. Do not introduce a second dialog or lifecycle framework into Electron applications.
- **craft-csv:** already covered at the Brightdesk-Engine foundation level; compare behavior and tests before any replacement or extension.
- **craft-xlsx / craft-docx / craft-pptx / craft-opc / craft-cfb / craft-drawingml:** use only for demonstrable import/export gaps in the corresponding product. Decks already vendors a selected subset. Pages and Sheets already have separate product engines.
- **craft-audio / craft-audio-dsp / craft-asr:** evaluate only in Brightdesk-Voice or explicit dictation workflows; preserve offline operation, explicit microphone consent, model licensing and the separate voice licensing requirement.
- **craft-font-*:** review with Brightdesk-Fonts and its font licences; never bypass font EULAs or fetch unapproved font sources.

## Explicit exclusions for Brightdesk

Do not import or enable upstream crates merely because they exist. In particular, exclude cloud sync/storage, hosted APIs, account/subscription/billing, telemetry/analytics/crash reporting, remote AI/provider connections, and any feature that uploads customer documents or text. Exclude PDF conversion and do not add PDF reader/writer/rasterization functionality under this review. Exclude mobile-only crates and unrelated creative formats unless a Brightdesk product has a documented requirement.

## Required integration gate

For every future import:

1. Record the exact upstream commit, source file hashes, selected licence, NOTICE/attribution, and all transitive dependencies.
2. Confirm that the capability is absent from the owning Brightdesk product and shared libraries.
3. Adapt it to Brightdesk's supported Rust toolchain, offline/local-first policy, product branding and platform matrix.
4. Add focused unit, malformed-input/bounds, compatibility and cross-platform tests.
5. Wire it through the owning product's actual adapter/UI/API; a crate compiling in isolation is not a completed product integration.
6. Run the product's tests, licence verification, native build and relevant installer checks before pushing to main.

## Status

The existing Brightdesk-Engine CSV and spreadsheet foundations are committed. This review does not claim that all 265 upstream crates have been imported or that all product UIs are integrated. The next work must be driven by the specific missing capability in each product, not by copying the upstream monorepo wholesale.
