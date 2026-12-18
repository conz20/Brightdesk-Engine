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
- The result returns calculated cell values and spreadsheet error strings. The versioned DTO can represent array values, but the first native formula pilot rejects dynamic-array formulas because the current Sheets grid does not render spill ranges.
- Cross-worksheet references are evaluated by the shared calculation engine.

## Brightdesk limits enforced at the boundary

| Limit | Value |
|---|---:|
| Worksheets | 256 |
| Input / output cells | 250,000 |
| Estimated request size | 50 MiB |
| Native JSON input | 50 MiB |
| Native JSON output | 50 MiB |
| Cell text | 32,767 UTF-16 code units |
| Coordinates | 1,048,576 rows × 16,384 columns |
| Returned array nesting | 32 levels |
| Returned value nodes | 250,000 |

The request-size estimate is based on in-memory strings and record overhead, not exact serialized JSON size. The Node-API layer also rejects JSON strings over 50 MiB before deserialization.

## Selected source graph

The wrapper directly depends on GridCraft `calc`, `core`, `formula` and `model`; the calculation closure also includes `functions`, `numfmt` and `math`. The selected dependency closure was inspected from the pinned upstream lockfile and contains no Git-sourced packages. This is a source-manifest and lockfile inspection, not a completed build or full third-party licence audit.

The pinned GridCraft evaluator enforces a deterministic per-formula work ceiling of 268,435,456 units (`16 × MAX_CELLS`, where `MAX_CELLS = 16,000,000`), a 400-level evaluation-depth guard and a 256-level parser nesting limit. Each formula evaluation receives its own budget; there is no shared workbook-wide operation-count budget in this Engine API. The Brightdesk output-size limit is checked after GridCraft has evaluated the workbook, so it does not bound all intermediate work. Brightdesk Sheets places the native addon in an isolated Electron utility process and terminates that worker after a 120-second request timeout. This is a hard process stop rather than cooperative cancellation. A shared workbook-wide budget or stronger evidence that the existing formula/reference caps and worker timeout are sufficient remains a production gate before untrusted or very large workbooks can be enabled.

## Formula input and coercion contract

The pinned GridCraft parser distinguishes a cell's stored type from a formula argument's context:

- Blank referenced cells are `Empty`; arithmetic coercion treats `Empty` as zero.
- Common unquoted numeric input formats (grouped thousands, percentages, currency, mixed fractions and parenthesized negatives) are parsed as numeric cell values.
- A leading apostrophe stores the following content as text. In scalar arithmetic, numeric text can still be coerced; in reference arrays, text is skipped by SUM/AVERAGE/MIN/MAX/COUNT and remains non-empty for COUNTA.
- Direct numeric-text function arguments are coerced by SUM/AVERAGE/MIN/MAX and counted by COUNT when parseable. COUNTA counts an explicitly supplied empty text argument.
- COUNT ignores errors in referenced arrays; COUNTA counts error values as non-empty; other current aggregates propagate referenced errors.

Brightdesk Sheets has regression coverage for this contract. Matching Rust adapter tests are committed on the draft branch but remain unexecuted while GitHub Actions cannot allocate an Engine runner; do not treat this section as a successful native build or runtime verification.

## Not included in this phase

This Engine crate does not own the XLSX/CSV adapter, file persistence or workbook UI. The matching Brightdesk Sheets draft PR #88 already connects the optional in-memory Engine request to its ExcelJS byte-buffer adapter and local open/export paths, with product-side exact-parity checks and JavaScript fallback. That integration remains experimental: the native Engine must compile and pass its Rust, Clippy and Node-API checks, and packaged Windows/macOS/Linux qualification must complete before activation.

XLSX import/export, CSV/file handling, charts, printing, clipboard, automation, upstream desktop/web UI, updater, MCP, PDF writer and package/release workflows are not included in this calculation boundary. Printing continues through Brightdesk's shared Printing repository and Sheets' own print settings.

## Microsoft Excel ↔ GridCraft XLSX file adapter (owned by Brightdesk Sheets)

**Status:** the local XLSX byte-buffer adapter is implemented in the matching Brightdesk Sheets draft branch. This Engine repository remains the calculation-only API.

The Excel–GridCraft peer connection is hosted by Brightdesk Sheets' local main process:

- Excel-authored XLSX bytes are read and normalized by the existing ExcelJS dependency in Brightdesk Sheets.
- Sheets sends the supported workbook values and formulas through this Engine's versioned in-memory calculation DTO.
- This Engine validates the request and runs the selected GridCraft calculation/model implementation.
- Brightdesk Sheets compares every returned cell with its own JavaScript calculator. Only a complete exact match can be used.
- ExcelJS writes verified formula cached results into an XLSX byte buffer that can be opened by Microsoft Excel.

The Engine receives no file handles, filesystem paths or XLSX byte buffers through the calculation API. It remains a local in-memory calculation boundary with no file or network access.

The upstream GridCraft gridcraft-xlsx crate is intentionally **not** added to this Engine workspace. Its dependency closure includes Git-sourced craft-* packages, which are outside the selected, no-Git-source calculation dependency policy. ExcelJS already exists in Brightdesk Sheets and owns the XLSX format boundary; GridCraft remains the selected calculation implementation behind the Engine DTO.

The matching [Brightdesk Sheets PR #88](https://github.com/conz20/Brightdesk-Sheets/pull/88) contains the local file adapter, open/export integration, exact-parity fallback and regression tests. This is file-level workbook interoperability, not live control of the Excel process or a call to Microsoft's private Excel calculation engine.

## Verification state

The Rust crates include regression tests for arithmetic, formula dependencies, cross-sheet references, rejection of dynamic-array formulas outside the current pilot, formula errors, invalid and duplicate cells/sheets, text and cell limits, API version rejection, and native JSON round-tripping. The matching Sheets PR #88 passed its exact-current-head GitHub Actions run #878 (`49219939290`): 444 tests, 442 passed, 0 failed and 2 skipped; release preflight READY. The Engine workflow has repeatedly failed before runner assignment (`runner_id: 0`, zero steps), so no successful Rust build, test, formatting, Clippy or Node-API smoke-test result is claimed yet. Production approval remains **NOT GRANTED**.
