# Brightdesk spreadsheet engine API

**Status:** first calculation-boundary implementation; draft integration only.  
**API version:** 1  
**GridCraft source:** `storytold/gridcraft` at `a13d6261ae6585032c7150415f3609950eda4cc7`.

## Ownership

Brightdesk owns this crate's request, response, validation and compatibility contract. GridCraft's types stay inside `brightdesk-spreadsheet-engine`; they are not a public Brightdesk API.

Brightdesk Sheets continues to own its live workbook model, file formats, local storage, undo/redo, user interface and product workflow. This crate receives an in-memory snapshot and returns calculated cell values. It does not read or write files, use the network, perform remote processing, or load UI components.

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
| Cell text | 32,767 UTF-16 code units |
| Coordinates | 1,048,576 rows × 16,384 columns |
| Returned array nesting | 32 levels |
| Returned value nodes | 250,000 |

These limits match the current Sheets project boundaries where applicable. Request size is an estimate based on the in-memory request strings and record overhead, not a serialized JSON byte count.

## Selected source graph

The wrapper directly depends on GridCraft `calc`, `core` and `model`; the calculation dependency brings in `formula`, `functions`, `numfmt` and `math`. The selected dependency closure was inspected from the pinned upstream lockfile and contains no Git-sourced packages. This is a source-manifest and lockfile inspection, not a completed build or full third-party licence audit.

The GridCraft evaluator currently defines its own internal per-array and work bounds. The Brightdesk output limit is enforced after evaluation, so a stricter cancellable per-request work budget remains a production gate before untrusted or very large workbooks can be enabled.

## Not included in this phase

The native Node-API module and the Sheets JavaScript bridge are separate follow-up changes. The existing Sheets JavaScript formula path remains the fallback until the native module, workbook mapping, save/reopen behaviour and formula-parity tests pass on Windows, macOS and Linux.

XLSX import/export, CSV/file handling, charts, printing, clipboard, automation, upstream desktop/web UI, updater, MCP, PDF writer and package/release workflows are not included in this calculation boundary. Printing continues through Brightdesk's shared Printing repository and Sheets' own print settings.

## Verification state

The crate includes regression tests for arithmetic, formula dependencies, cross-sheet references, dynamic-array spills, formula errors, invalid and duplicate cells/sheets, text limits, cell limits and API version rejection. The GitHub-hosted Engine job has twice failed before runner assignment (no steps or logs), so no successful Rust build, test, formatting or Clippy result is claimed yet. Production approval remains **NOT GRANTED**.
