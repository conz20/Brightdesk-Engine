# Brightdesk spreadsheet engine integration contract

**Status:** implemented as a draft API on this branch; not a production dependency.
**Owner:** Brightdesk Engine.
**Consumer:** Brightdesk Sheets.
**Calculation source candidate:** selected GridCraft 0.20.0 crates from the pinned `vendor/upstream/gridcraft` revision.

## Three-way product relationship

The customer-facing product is always Brightdesk Sheets. It owns the workbook and controls both compatibility edges:

1. **Brightdesk Sheets ↔ Microsoft Excel:** Sheets imports and exports supported XLSX workbooks and validates workbook behaviour against Excel-compatible fixtures and publicly documented expectations.
2. **Brightdesk Sheets ↔ GridCraft:** Sheets sends an immutable, bounded workbook snapshot through this Brightdesk-owned API. The Engine wrapper calls selected GridCraft calculation/model crates and returns Brightdesk-owned result types.
3. **Microsoft Excel ↔ GridCraft:** the shared Excel workbook semantics are mediated by Brightdesk Sheets. Sheets imports an Excel workbook, normalizes it into its own model, submits the supported calculation snapshot to GridCraft through this API, maps results back, and exports XLSX. This is a compatibility/test relationship, not a direct call to Microsoft's private Excel engine.

Excel is not a runtime dependency. Do not add Microsoft 365, an Excel installation, an Office account, remote Office services or proprietary Microsoft code to the product. The Engine must not own a product UI or customer workbook storage.

## Responsibility split

- **Brightdesk Sheets** remains authoritative for the persisted workbook schema, local file access, XLSX/CSV import/export, undo/redo history, user interface, selection state, workbook migration and save/reopen behaviour.
- **Brightdesk Engine** owns the stable Brightdesk DTO boundary and the local calculation implementation.
- **GridCraft** remains an internal implementation detail behind the wrapper. Do not expose upstream Rust types as the long-term product API.
- **Brightdesk Printing** remains responsible for operating-system print integration. Sheets owns spreadsheet page setup and prepares content to print.
- The existing Sheets JavaScript calculation path remains available until parity is proven for every operation enabled through the native adapter.

## Implemented version 1 adapter

The current implementation is calculation-only. It has no XLSX parser, file persistence, chart renderer, printing, automation, UI command or workbook migration feature.

### Request

`CalculationRequest` is JSON-serialisable and contains:

- `api_version: u32` — must equal `1`;
- `date_system` — `excel_1900` by default or `excel_1904`;
- JSON enum values are explicitly serialized as `excel_1900` and `excel_1904` (not inferred from Rust variant names); native-boundary tests cover both exact strings.
- `worksheets[]` — named worksheets;
- `worksheets[].cells[]` — sparse cell inputs with zero-based `row`, zero-based `column` and raw `input` text.

A formula is supplied using ordinary leading-`=` formula text. The request calculates the full supplied workbook snapshot; it does not currently define an active-sheet identifier, operation selector or partial calculation scope.

### Response

`CalculationResult` contains `api_version: 1` and the calculated `worksheets[]`. Each worksheet contains sparse `cells[]` with zero-based coordinates and a typed `value`:

- `empty`;
- `number` with a finite numeric value;
- `text`;
- `boolean`;
- `error` with the upstream error text code;
- `array` with row/column dimensions and nested typed values.

Errors caused by invalid requests are returned as Node-API errors. Formula errors are represented as cell values. The DTO is Brightdesk-owned; GridCraft's internal types do not cross the Node-API boundary.

### Current bounds

- 256 worksheets;
- 250,000 input cells and 250,000 total result cells/values;
- 50 MiB maximum JSON request and 50 MiB maximum serialized JSON response;
- 32,767 UTF-16 code units per cell input;
- maximum nesting depth of 32 for returned array values;
- row and column coordinates are validated against the GridCraft worksheet limits.

The Node-API boundary checks the actual UTF-8 JSON byte length before deserialization. The engine also enforces worksheet, cell, coordinate, duplicate-cell, worksheet-name, cell-text and result-shape limits. The experimental calculation pilot additionally rejects more than **512 formula cells**, **65,536 combined UTF-16 formula-source units**, **1,000,000 total referenced worksheet cells**, or **250,000 cells in any one formula range** before it calls GridCraft recalculation. It allows only arithmetic operators and the current Brightdesk aggregate functions SUM, AVERAGE, MIN, MAX, COUNT and COUNTA; whole-row/whole-column references, 3-D worksheet spans, dynamic arrays, names, structured references, lambdas and unsupported operators are rejected. Brightdesk Sheets applies matching limits and a conservative syntax pre-check before sending a request. The pinned GridCraft evaluator additionally applies a deterministic per-formula work ceiling of 268,435,456 units (`16 × MAX_CELLS`, with `MAX_CELLS = 16,000,000`), a 400-level evaluation-depth guard and a 256-level parser nesting limit. Each formula receives a fresh evaluator budget, so this is not a shared workbook-wide operation-count budget. Brightdesk Sheets also enforces a 120-second wall-clock request timeout and terminates the isolated Electron utility-process worker when it expires; this is a hard process stop, not cooperative Rust cancellation, and the timed-out worker is marked unavailable for the rest of that app session. A stricter shared workbook-wide budget and supported-platform performance evidence remain production gates. Any limit increase requires a separate product and performance review.

### Node-API surface

The spreadsheet addon is separate from `brightdesk-language-native` and currently exposes:

- `calculateWorkbook(requestJson)` — validates/parses JSON, calculates the workbook snapshot and returns result JSON;
- `spreadsheetEngineInfo()` — reports the API version and local/no-network processing metadata.

The addon performs no filesystem, network, telemetry, account, cloud-sync, updater or remote-processing operation. The Electron host in Sheets runs it in a separate utility process, uses startup/request timeouts and terminates the worker on timeout. The current Engine API does not expose cooperative cancellation or a shared workbook-wide operation-count budget. The pinned GridCraft evaluator does provide a deterministic per-formula work ceiling and recursion-depth guard, while the Sheets host has a 120-second hard worker-termination timeout. These protections do not amount to a shared workbook-wide budget; validating acceptable worst-case performance and deciding whether a stricter aggregate work budget is required remain production gates.

## Sheets integration rules

- Do not pass a mutable live workbook object, file handle or filesystem path across the native boundary.
- Do not make the GridCraft workbook model the persisted Brightdesk file format.
- Do not silently drop unsupported workbook content when constructing an engine request.
- Do not replace Sheets' proven JavaScript calculation path until parity is demonstrated.
- Do not apply native results solely because the response JSON is syntactically valid. A native-enabled operation must be covered by explicit parity fixtures.
- Dynamic-array results are represented by the Engine DTO for future work, but dynamic-array formulas are rejected by the first native pilot because the current Sheets grid does not render spill ranges. The Sheets client therefore keeps such workbooks on the JavaScript path.
- The current Sheets client excludes Brightdesk formula modules/named ranges from the native request. These require a deliberate mapping before native calculation can handle them.
- The matching Sheets draft PR #88 preserves ExcelJS `workbook.properties.date1904` as the Brightdesk workbook `dateSystem`, restores it on XLSX export, and sends `excel_1900` or `excel_1904` through this DTO. Its current exact-head workflow #878 (`49219939290`) passed 444 tests: 442 passed, 0 failed and 2 skipped. The passing suite includes the 1900/1904 date-system import/export and save/reopen coverage, as well as the local ExcelJS/GridCraft file bridge and parity fallback. The Engine-side native serde tests cover both exact date wire names, but remain unverified until the Rust workflow can run.

## Compatibility requirements

Before enabling any native calculation operation, compare native results with the existing Brightdesk implementation and Excel-compatible expected fixtures for:

- numeric, text, blank and boolean inputs;
- formula parsing, precedence, direct references and cross-worksheet references;
- each explicitly supported worksheet function and unknown-function behaviour;
- divide-by-zero, invalid references, circular references and error propagation;
- dates, both Excel date systems, locale-sensitive input and AUD/currency display;
- recalculation after edits, undo and redo;
- save/reopen and XLSX import/export round trips;
- malformed, oversized and adversarial workbook snapshots;
- worker startup failure, worker exit, timeout and fallback behaviour.

Only operations with passing coverage may use the native path. Unsupported features remain on the existing Brightdesk path.

## Formula input and coercion compatibility

The selected GridCraft 0.20.0 parser/evaluator defines the typed-input target for the six-function pilot:

- Blank references coerce to zero in arithmetic, including cross-sheet references.
- Numeric text in scalar arithmetic can be coerced; common typed numeric forms include grouped thousands, percentages, currency, mixed fractions and parenthesized negatives.
- Text forced with a leading apostrophe remains text in reference ranges: SUM/AVERAGE/MIN/MAX/COUNT skip it, while COUNTA counts it. Direct numeric-text function arguments follow scalar coercion rules.
- COUNT ignores error values in referenced arrays; COUNTA counts errors as non-empty; SUM/AVERAGE/MIN/MAX propagate referenced errors. Division by zero returns `#DIV/0!`.

These cases are now represented in Brightdesk Sheets' exact-head test suite and mirrored in Engine Rust contract tests. The Rust tests are committed but have not been run: the latest Engine workflow attempt, run #227 (`49258150466`), failed before runner assignment (`runner_id: 0`, zero steps). The latest Sheets run #974 (`49257927674`) passed 461 tests (459 passed, 0 failed, 2 skipped), plus release preflight and the configured high-severity npm audit gate. This validates the Sheets-side path only; it does not replace a successful Engine build and test run.

## Source and dependency gates

The pinned GridCraft workspace includes other workspace packages and Git-sourced components used by parts of its broader application and file-format stack. A crate's direct manifest is not a complete dependency audit.

The current adapter directly declares `gridcraft-calc`, `gridcraft-core`, `gridcraft-formula` and `gridcraft-model`. `gridcraft-functions`, `gridcraft-math` and `gridcraft-numfmt` are brought in transitively by the selected calculation crates. A committed lockfile-scope regression test ensures that no Git-sourced Cargo package, GridCraft UI/windowing framework or updater enters the Engine dependency closure.

For each selected crate:

- inspect the exact source revision and file-level notices;
- resolve and record the complete transitive dependency graph;
- prove the calculation-only graph does not pull in unapproved Git dependencies;
- retain applicable MIT/Apache-2.0 and third-party notices;
- exclude GridCraft UI, desktop/web app, CLI, MCP, automation, updater, sandbox, PDF and packaging components;
- run upstream tests and Brightdesk adapter tests using the approved Brightdesk toolchain.

The GridCraft submodule is a reproducible source reference, not by itself an approved runtime dependency.

## Rollout sequence

1. Complete the selected-source dependency and licence report.
2. Run Rust formatting, Engine unit tests, Clippy and native Node-API smoke tests.
3. Add or refine Sheets-side bridge tests, retaining fallback behaviour and workbook preservation.
4. Add date-system preservation and parity-tested mapping from XLSX workbooks.
5. Run Linux, Windows and macOS native builds and packaged offline smoke tests.
6. Expand the formula/function compatibility matrix and Excel-compatible workbook fixtures.
7. Enable only individually verified calculation capabilities.

## Current verification status

The code and focused tests are present on the draft integration branch. The routine quality workflow currently uses a GitHub-hosted `windows-latest` runner as a diagnostic after Ubuntu 24.04, Ubuntu 22.04 and Windows-latest attempts failed before runner assignment. The separate manual qualification workflow retains Linux x64 on `ubuntu-24.04` and Windows x64 on `windows-latest`, selected through its manual platform input. The Windows-latest attempt in run #216 (`49224085003`) on Engine head `4d61ddddd1a9085482d53abf22e2a6540575bc33` also failed before runner assignment (`runner_id: 0`, no runner name and zero steps). These failures do not identify the account or repository setting responsible; they are not Rust compiler or test failures. No Rust compilation, formatting, Clippy, Engine unit-test or Node-API smoke-test result is claimed for this spreadsheet branch yet. The matching [Brightdesk Sheets PR #88](https://github.com/conz20/Brightdesk-Sheets/pull/88) carries the optional host/client, matching formula pre-checks and product-side fallback.

No production dependency, customer-facing activation or release is approved by this proposal.
