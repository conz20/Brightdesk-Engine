# craft-libs portfolio integration

## Current upstream review

- Upstream: https://github.com/storytold/craft-libs
- Reviewed upstream main: 524911287259e875484cfe4debb8f7c0f86c6c24
- Reviewed workspace size: 161 crates listed in the upstream README at that revision.
- Engine-import source revision: 709531f89e16255c32fa5db2ebcf222e29f9d75b
- Licence: MIT OR Apache-2.0; both licence texts are retained in licenses/craft-libs/.

The 161-crate inventory was reviewed and grouped by product area. Detailed source, dependency, licensing and product-fit checks were then made on relevant candidate crates and the existing Brightdesk integrations described below. The result is selective adoption, not a copy of the upstream monorepo.

## Shared Engine subset

Selected portable primitives from upstream crates/sheet and crates/csv are vendored under crates/brightdesk-engine-core/src/spreadsheet/ and crates/brightdesk-engine-core/src/csv/, exposed as brightdesk_engine_core::spreadsheet and brightdesk_engine_core::csv.

They provide:
- Zero-based cell references and ranges, including A1 parsing/formatting and whole-row/whole-column references.
- Sheet-name quoting helpers.
- Shared stored cell values and spreadsheet error values.
- Sheet visibility.
- Shared horizontal/vertical alignment, underline, script, border and fill-pattern enums.
- Excel built-in number formats and its indexed colour palette.
- BOM-aware local text decoding, delimiter detection, bounded CSV/TSV record parsing, and CSV field quoting.

The Engine subset has no external runtime dependencies. Upstream memchr calls in the selected CSV routines were replaced with standard-library byte scans. The imported modules retain their upstream rustfmt layout, and their unit tests run with the brightdesk-engine-core test suite.

## Product integrations already present

### Brightdesk Pages

Pages has a separate, Brightdesk-owned vendor/wordcraft-core workspace pinned to craft-libs commit 823197fcff9ec689f6e09abca9d6976f64f06f84. Its lockfile includes the document-format crates it uses, including DOCX, XLSX, XLS, ODS/ODF, RTF, XML, ZIP, CFB, DrawingML, shared sheet and word-model components, fonts, HTML, Markdown, LaTeX and proofing support. Its Brightdesk adapter owns the local file boundary; the Rust adapter communicates through its defined local process protocol. These format engines are not duplicated in the shared Engine.

### Brightdesk Decks

Decks vendors six crates from craft-libs commit 82ae5969349f2f70175011e01983eea32e4ae905: craft-cfb, craft-drawingml, craft-opc, craft-pptx, craft-xml and craft-zip. The repository retains upstream source, original manifests, MIT licence and attribution. tests/craft-libs-source-integrity.test.js verifies the recorded Git blob hashes for 80 source files, manifests and notices. This existing, pinned adapter is kept separate from the Engine to preserve its tested dependency boundary.

### Brightdesk Sheets

Sheets now opens legacy .slk SYLK files through its normal desktop file picker and import service. The Brightdesk JavaScript reader is informed by the craft-csv SYLK reader at the Pages-pinned revision above, but is implemented for Sheets' Node/Electron boundary rather than adding a Rust crate and its dependency closure. It enforces a 50 MB file limit and 250,000-cell workbook limit, converts supported R1C1 formulas to A1, retains supported values and number-format categories, and reports unsupported column widths or skipped cell records. Its parser and file-service integration have automated tests. It is a bounded single-sheet import, not a full SYLK round-trip implementation.

## Deliberately not imported

- Complete DOCX, XLSX, PPTX, ODS, RTF, XML, ZIP, CFB, font and word-model engines are already adopted in their appropriate product repositories. Copying them again into Engine would create duplicate implementations and dependency closures.
- craft-sheet is not copied as another workbook model: Sheets owns GridCraft, Pages has its own adapter, and Engine exposes only shared primitives.
- craft-atomic and craft-settings are not added. The atomic crate contains cross-platform file and metadata behavior with target-specific dependencies; it needs a separate Windows/macOS/Linux safety and recovery review before it can become a shared write boundary. Existing Brightdesk product stores already implement product-specific local-save safeguards. The settings crate would also add a separate TOML configuration model and the atomic dependency without an established product integration need.
- Font catalogue and font-store functionality remains within the Brightdesk-Fonts and product font boundaries; no second font catalogue is added to Engine.
- PDF readers, writers and conversion code are not adopted. Brightdesk's product scope excludes PDF conversion and PDF processing; existing print-to-PDF affordances are not expanded by this integration.
- Cloud, account, hosted API, remote AI, application UI, updater, server and MCP modules are outside Brightdesk's offline, account-free desktop runtime.
- Audio/video, 3D, CAD, specialist imaging and unrelated media-format crates do not fill an identified gap in the ten-product office suite.

No new runtime dependency was added to Brightdesk Engine for this work. The Sheets SYLK reader is local-only and does not upload workbook content or use remote services.

## Integration boundary

The Engine modules are reusable library primitives, not a claim that every Brightdesk product now consumes those Rust APIs. Pages and Decks retain their verified product-specific source boundaries; Sheets consumes the bounded SYLK reader through its own tested file-service path. Any future cross-product adoption must have a named owning repository, an explicit API, a dependency and licence review, import/export fixtures, and target-platform checks before it is described as a customer-facing capability.

No PDF conversion or PDF processing is added.
