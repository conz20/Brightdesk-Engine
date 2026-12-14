# Microsoft Excel ↔ GridCraft workbook interchange

**Status:** local XLSX byte-buffer adapter implemented and covered by the matching Brightdesk Sheets exact-head test workflow; Engine native build remains unverified.
**Owner of file-format boundary:** Brightdesk Sheets (existing ExcelJS dependency).
**Calculation implementation:** selected GridCraft crates behind this Brightdesk Engine repository's in-memory API.
**Initial format:** ordinary local XLSX workbooks.

## Peer connection

Excel and GridCraft interoperate through a workbook-file path:

1. Microsoft Excel saves an XLSX workbook.
2. Brightdesk Sheets reads the workbook bytes with its existing ExcelJS dependency and maps supported cell inputs, worksheets and formulas into the Brightdesk-owned versioned calculation request.
3. The request crosses the existing Brightdesk Engine Node-API calculation contract. The Engine runs the selected GridCraft calculation/model implementation locally.
4. Sheets compares the complete returned result with its JavaScript calculator. It rejects every native result that differs or contains missing/extra cells.
5. If exact parity passes, ExcelJS writes the verified values into formula cached results and produces an XLSX buffer that Excel can open.

This is a **file-level two-way connection** between Excel workbooks and GridCraft calculation results. It is hosted by Brightdesk Sheets' local main process; it is not a direct API into the Excel application, and it does not use Microsoft's private Excel calculation engine, Office COM automation, Microsoft Graph, Microsoft 365, cloud services or network processing.

## Why Engine does not parse XLSX directly

This Engine's responsibility is the bounded, in-memory calculation contract. It accepts Brightdesk-owned JSON DTOs and returns typed calculation results; it does not receive file paths or file bytes.

The pinned GridCraft source has a separate gridcraft-xlsx crate, but that crate's dependency graph includes Git-sourced craft-* packages. Those packages are deliberately excluded from Brightdesk Engine's selected Cargo closure. Adding them would undo the dependency isolation already enforced by the Engine lockfile checks.

Brightdesk Sheets therefore uses ExcelJS, already present in its approved npm dependency set, for both XLSX read and write. The selected GridCraft calculation/model crates remain behind this Engine API. No new Cargo source dependency or remote runtime service is introduced.

## Current Sheets implementation

The matching Brightdesk Sheets PR #88 adds:

- src/excel-gridcraft-bridge.js: byte-buffer adapter that bounds file size, worksheet count, grid dimensions and workbook area; converts supported ExcelJS cells into a versioned Brightdesk calculation snapshot; submits that snapshot to the local Engine host; validates the typed result; checks exact cell-by-cell parity with Brightdesk's JavaScript formula calculator; and writes verified cached formula results to a new XLSX buffer.
- Main-process wiring for XLSX open and export. Open/inspection never modifies the source file. Export starts with the ordinary Brightdesk workbook export and replaces it with bridge output only when every verification gate succeeds.
- Renderer-side parity verification before using a returned calculation as the displayed result.
- Regression tests for two-sheet cross-worksheet formula exchange, SUM and AVERAGE result caches, date-system and style preservation, formula mismatch rejection, unsupported formulas and byte-size limits.

## Initial scope and limits

Only ordinary XLSX files are sent through this bridge. Macro-enabled XLSM, VBA execution, external links, embedded scripts, data connections and unsupported workbook parts are excluded.

The current formula pilot is limited to 512 formula cells, 65,536 combined UTF-16 formula-source units, 1,000,000 referenced worksheet cells and 250,000 cells per formula range. It admits basic arithmetic plus SUM, AVERAGE, MIN, MAX, COUNT and COUNTA. The bridge uses the existing 50 MiB file boundary, 256-worksheet cap and 250,000-cell workbook-area limit.

ExcelJS round trips preserve the supported structures represented by ExcelJS, but this adapter does not claim full fidelity for every Excel extension or unsupported workbook part. Any formula/result mismatch, unsupported value, malformed response or unavailable engine leaves Brightdesk's ordinary JavaScript path and export available.

## Verification boundary

The Engine API and Rust implementation remain calculation-only. The matching Brightdesk Sheets PR #88 passed its current exact-head workflow #878 (`49219939290`): 444 tests, 442 passed, 0 failed and 2 skipped. Its Excel–GridCraft bridge, fallback, unsupported-workbook handling and date-system checks are included. The Engine's exact-head Rust build and test suite still require a runner-backed success; run #208 (`49220856345`) failed before runner allocation (`runner_id: 0`, no steps). Packaged native calculation remains disabled until Engine compile/test/Clippy/Node-API checks, dependency/licence review, deterministic resource budgeting, offline checks and platform qualification on Windows, macOS and Linux all pass.
