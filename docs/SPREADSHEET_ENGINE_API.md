# Brightdesk spreadsheet engine API

**Status:** first calculation boundary and local Node-API bridge; draft integration only.  
**API version:** 1  
**GridCraft source:** `storytold/gridcraft` at `a13d6261ae6585032c7150415f3609950eda4cc7`.

## Ownership

Brightdesk owns the request, response, validation and compatibility contract. GridCraft types stay inside `brightdesk-spreadsheet-engine`; they are not a public Brightdesk API.

Brightdesk Sheets continues to own its live workbook model, file formats, local storage, undo/redo, user interface and product workflow. The Rust crate receives an in-memory snapshot and returns calculated cell values. It does not read or write files, use the network, perform remote processing, or load UI components.

## Local Node-API bridge

The separate `brightdesk-spreadsheet-native` crate exposes:

- `spreadsheetEngineInfo()` — static engine metadata and API version.
- `calculateWorkbook(requestJson)` — validates the JSON byte limit, deserializes a versioned request, calculates locally and returns versioned result JSON.

The spelling addon remains separate. This spreadsheet bridge makes no network calls and does not take filesystem paths or customer document uploads.

## First API

- Versioned `CalculationRequest` and `CalculationResult` structures are serializable with Serde.
- Inputs identify worksheets and use zero-based row and column positions.
- Entered values use GridCraft's typed-input parser; formula inputs use a leading `=`.
- The result returns calculated cell values, spreadsheet error strings, and dynamic-array spill cells.
- Cross-worksheet references are evaluated by the shared calculation engine.

## Brightdesk limits enforced at the boundary

| Limit | Value |
|---|---:|
| Worksheets | 256 |
| Input / output cells | 250,000 |
| Estimated request size | 50 MiB |
| Native JSON input | 50 MiB |
| Cell text | 32,767 UTF-16 code units |
| Coordinates | 1,048,576 rows × 16,384 columns |
| Returned array nesting | 32 levels |
| Returned value nodes | 250,000 |

The request-size estimate is based on in-memory strings and record overhead, not exact serialized JSON size. The Node-API layer also rejects JSON strings over 50 MiB before deserialization.

## Selected source graph

The wrapper directly depends on GridCraft `calc`, `core` and `model`; the calculation dependency brings in `formula`, `functions`, `numfmt` and `math`. The selected dependency closure was inspected from the pinned upstream lockfile and contains no Git-sourced packages. This is a source-manifest and lockfile inspection, not a completed build or full third-party licence audit.

The GridCraft evaluator currently defines its own internal per-array and work bounds. The Brightdesk output limit is enforced after evaluation, so a stricter cancellable per-request work budget remains a production gate before untrusted or very large workbooks can be enabled.

## Not included in this phase

The Sheets JavaScript bridge and workbook mapping are still to be connected. The current Sheets JavaScript formula path remains the fallback until a packaged native addon, workbook mapping, save/reopen behaviour and formula-parity tests pass on Windows, macOS and Linux.

XLSX import/export, CSV/file handling, charts, printing, clipboard, automation, upstream desktop/web UI, updater, MCP, PDF writer and package/release workflows are not included in this calculation boundary. Printing continues through Brightdesk's shared Printing repository and Sheets' own print settings.

## Direct Microsoft Excel ↔ GridCraft XLSX peer link

**Status:** planned follow-on; not implemented by this calculation-only PR.

The required three-way product topology has three two-way peer edges. The direct Excel–GridCraft edge is a local XLSX workbook interchange path and does not require a running Brightdesk Sheets session:

- Excel-authored .xlsx bytes are read by GridCraft's XLSX parser.
- GridCraft workbook bytes are written as .xlsx and can be opened by Excel.
- Brightdesk Sheets has its own separate Excel-compatible XLSX connection and its own separate in-memory calculation connection to GridCraft.

The pinned GridCraft source exposes byte-oriented XLSX entry points in its gridcraft-xlsx crate: read_xlsx(bytes) and write_xlsx(workbook). These APIs are present in source, but gridcraft-xlsx is **not** a dependency of the current Brightdesk Engine calculation adapter. The current API deliberately receives and returns in-memory calculation DTOs only.

The follow-on implementation must add an explicitly reviewed XLSX adapter and bounded Node-API byte-buffer operations. It must review the full dependency and licence closure, enforce compressed and decompressed input limits, surface GridCraft read warnings, validate calculation budgets before recalculation, and avoid executing macros, external links, scripts or data connections. The first proof is ordinary .xlsx only; macro-enabled .xlsm and VBA are out of scope.

See the [direct Excel–GridCraft interchange design](EXCEL_GRIDCRAFT_DIRECT_INTERCHANGE.md) for the peer contract and acceptance checks. A source-level API inspection is not proof that the Engine bridge builds or that Microsoft Excel compatibility has passed. Do not mark this edge complete until exact-head Rust tests, byte-buffer Node-API tests, fixture round trips and native platform qualification pass.

## Verification state

The Rust crates include regression tests for arithmetic, formula dependencies, cross-sheet references, dynamic-array spills, formula errors, invalid and duplicate cells/sheets, text and cell limits, API version rejection, and native JSON round-tripping. The GitHub-hosted Engine job has repeatedly failed before runner assignment (no steps or logs), so no successful Rust build, test, formatting or Clippy result is claimed yet. Production approval remains **NOT GRANTED**.
