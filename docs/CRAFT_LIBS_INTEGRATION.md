# craft-libs integration

## Source and provenance

- Upstream: https://github.com/storytold/craft-libs
- Source commit: `709531f89e16255c32fa5db2ebcf222e29f9d75b`
- Imported subset: `crates/sheet` plus selected delimited-text utilities from `crates/csv`.
- Licence: MIT OR Apache-2.0; both licence texts are retained in `licenses/craft-libs/`.

## What Brightdesk Engine now has

The source is vendored under `crates/brightdesk-engine-core/src/spreadsheet/` and `crates/brightdesk-engine-core/src/csv/`, exposed as `brightdesk_engine_core::spreadsheet` and `brightdesk_engine_core::csv`.

It provides:
- Zero-based cell references and ranges, including parsing/formatting A1 references and whole-row/whole-column ranges.
- Sheet-name quoting helpers.
- Shared stored cell values and spreadsheet error values.
- Sheet visibility.
- Shared horizontal/vertical alignment, underline, script, border and fill-pattern enums.
- Excel built-in number formats and its indexed colour palette.
- BOM-aware local text decoding, delimiter detection, bounded CSV/TSV record parsing, and CSV field quoting.

The code has no external runtime dependencies; CSV's upstream `memchr` calls were replaced with standard-library byte scans. Existing unit tests remain inside the imported modules and run with the `brightdesk-engine-core` test suite. The imported modules retain their upstream rustfmt layout; rustfmt skips those two module declarations while the rest of Brightdesk Engine keeps its existing project formatting.

The current upstream `main` revision inspected on 18 December 2026 is `524911287259e875484cfe4debb8f7c0f86c6c24`. It is 32 commits ahead of the imported revision, but the Git tree comparison found no changed source paths under the selected `crates/sheet/` and `crates/csv/` directories. No refresh of this selected subset was indicated by that comparison.

## Deliberately not imported

Brightdesk Sheets already contains the GridCraft source snapshot and owns its workbook model, formulas, file handling and import/export. Brightdesk Pages and Brightdesk Decks have their own product-specific document and presentation engines. Copying those complete engines into the shared Engine would create overlapping implementations without a tested shared interface.

The upstream CSV crate also contains a separate SYLK reader. That module has not been imported. A Brightdesk Sheets implementation would first need to enforce the product's 50 MB file and 250,000-cell limits, convert supported R1C1 formulas safely, surface fidelity limitations and pass product-level import tests. The upstream reader's 512 MB file limit must not become Brightdesk's product limit.

This change does not copy the upstream DOCX, XLSX, PPTX, ODS, RTF, ZIP, XML, PDF, font-store, cloud, account, AI or UI application crates. Those require separate dependency, overlap, licensing and product-integration checks before adoption. In particular, no PDF conversion or PDF processing is added.

## Product adoption boundary

These are platform-neutral shared primitives. They do not themselves read or write workbook files, calculate formulas, or expose a product-facing Node-API. They are not currently wired into Brightdesk Sheets' customer workflow and must not be described as a delivered Sheets feature.

Brightdesk Decks already has a separate local Craft subset (six crates) integrated into its DeckCraft PPTX adapter. Brightdesk Pages' research describes a possible `craft-web-host` bridge, but the complete embedded WordCraft web application is not a buildable Pages runtime feature. The pinned-source status, current consumers and outstanding gates are recorded in [the portfolio audit](CRAFT_LIBS_PORTFOLIO_AUDIT.md).

## Verification

The Engine main revision `66a4c2b00da6e2c3361c61d44040498a121c2929` passed the recorded GitHub Actions run [50292564031](https://github.com/conz20/Brightdesk-Engine/actions/runs/50292564031). That run covered the Rust workspace, formatting, Clippy, the native language addon build and its Node tests on the configured GitHub-hosted Linux runner. It did not prove product UI adoption or product installer readiness.
