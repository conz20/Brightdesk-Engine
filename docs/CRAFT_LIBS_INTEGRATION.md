# craft-libs integration

## Source and provenance

- Upstream: https://github.com/storytold/craft-libs
- Source commit: 709531f89e16255c32fa5db2ebcf222e29f9d75b
- Source date: 18 December 2026
- Imported subset: crates/sheet only.
- Licence: MIT OR Apache-2.0; both licence texts are retained in licenses/craft-libs/.

## What Brightdesk now has

The source is vendored under crates/brightdesk-engine-core/src/spreadsheet/ and crates/brightdesk-engine-core/src/csv/, exposed as brightdesk_engine_core::spreadsheet and brightdesk_engine_core::csv.

It provides:
- Zero-based cell references and ranges, including parsing/formatting A1 references and whole-row/whole-column ranges.
- Sheet-name quoting helpers.
- Shared stored cell values and spreadsheet error values.
- Sheet visibility.
- Shared horizontal/vertical alignment, underline, script, border and fill-pattern enums.
- Excel built-in number formats and its indexed colour palette.
- BOM-aware local text decoding, delimiter detection, bounded CSV/TSV record parsing, and CSV field quoting.

The code has no external runtime dependencies; CSV's upstream memchr calls were replaced with standard-library byte scans. Existing unit tests remain inside the imported modules and run with the brightdesk-engine-core test suite. The imported modules retain their upstream rustfmt layout; rustfmt skips those two module declarations while the rest of Brightdesk Engine keeps its existing project formatting.

## Deliberately not imported

Brightdesk Sheets already contains the GridCraft application source; Pages and Decks have their own product-specific format-engine sources. Duplicating those complete format engines in the shared engine would increase maintenance and licensing surface without establishing a new shared interface.

This change therefore does not copy the upstream DOCX, XLSX, PPTX, ODS, RTF, SYLK, ZIP, XML, PDF, font-store, cloud, account, AI or UI application crates. Those require separate dependency, overlap, licensing and product-integration checks before being brought across. In particular, no PDF conversion or PDF processing is added.

## Integration boundary

This commit adds reusable spreadsheet primitives to the shared Rust engine. Product applications must adopt the module through an explicit, tested versioned interface before the functionality is considered available in their customer-facing UI. It does not replace GridCraft's workbook model, calculation engine or file import/export implementation.
