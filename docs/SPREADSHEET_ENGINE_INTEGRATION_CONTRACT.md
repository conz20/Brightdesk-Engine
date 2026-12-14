# Brightdesk spreadsheet engine integration contract

**Status:** proposed interface; not a production dependency.
**Owner:** Brightdesk Engine.
**Consumer:** Brightdesk Sheets.
**Source candidate:** GridCraft pinned by the adjacent `vendor/upstream/gridcraft` submodule.

## Responsibility split

- Brightdesk Sheets remains authoritative for the persisted workbook schema, local file access, undo/redo history, user interface, selection state, workbook migration and save/reopen behaviour.
- Brightdesk Engine owns the shared calculation implementation and a stable Brightdesk-owned adapter. The adapter must not expose upstream Rust types as the long-term public interface.
- The Node-API boundary is a separate spreadsheet adapter. It must not be added to or coupled with `brightdesk-language-native`.
- Brightdesk Printing remains responsible for operating-system print integration. Brightdesk Sheets owns spreadsheet page setup and prepares the content to print.
- The existing JavaScript calculation path remains available until parity is proven for each operation enabled through the native adapter.

## Proposed adapter shape

Use a versioned, serialisable request/response boundary. The exact DTO fields must be finalised against the current Brightdesk workbook model before implementation; do not pass the live mutable workbook object or persistent file handles across the native boundary.

The contract must provide:

1. An explicit API version and operation name.
2. A bounded, immutable workbook snapshot prepared by Brightdesk Sheets.
3. A calculation request that identifies the active worksheet and the requested calculation scope.
4. Deterministic result values and structured errors, including cell/worksheet identity where available.
5. A clear unsupported-feature result. The adapter must never silently discard workbook features.
6. A cancellation/resource-limit outcome for workloads that exceed Brightdesk's approved bounds.
7. No filesystem access, network access, telemetry, accounts, cloud sync, updater, remote processing or external runtime dependency.

The initial API should expose calculation only. Workbook import/export, XLSX parsing, chart rendering, printing, automation and UI commands are separate capabilities and must not be smuggled into the calculation API.

## Compatibility requirements

Brightdesk Sheets currently enforces a 250,000-cell workbook limit, a 256-worksheet limit and a 50 MiB project-file limit in its file service. The adapter must reject snapshots outside the product's applicable limits before allocating engine state. Any future limit increase requires its own product and performance review.

Before enabling a native calculation operation, tests must compare the native result with the existing Brightdesk behaviour for:

- numeric values, text values, blanks and boolean values;
- formula parsing, precedence, references and cross-worksheet references;
- supported functions and unknown-function errors;
- divide-by-zero, invalid references, circular references and error propagation;
- dates, date systems, locale-sensitive input and AUD/currency display;
- recalculation after edits, undo and redo;
- save/reopen and XLSX import/export round trips;
- malformed, oversized and adversarial workbook snapshots.

Only explicitly covered operations may use the native path. Unsupported operations continue through the existing Brightdesk path.

## Source and dependency gates

The pinned GridCraft workspace declares its own Rust edition/toolchain and has workspace-level dependencies, including Git-sourced `craft-libs` components used by parts of the application and file-format stack. A crate's direct manifest is not a complete dependency audit.

For each selected crate:

- inspect the exact source revision and file-level notices;
- resolve and record the complete transitive dependency graph;
- prove the calculation-only graph does not pull in unapproved `craft-libs` Git dependencies;
- retain applicable MIT/Apache-2.0 and third-party notices;
- do not include GridCraft UI, desktop/web app, CLI, MCP, automation, updater, sandbox, PDF or packaging components;
- run upstream tests and Brightdesk adapter tests using the approved Brightdesk toolchain.

The GridCraft submodule is a reproducible source reference, not by itself an approved runtime dependency.

## Rollout sequence

1. Resolve the source-intake PR and its CI/rebase blockers.
2. Complete the selected-crate dependency and licence report.
3. Add a Brightdesk-owned calculation crate and focused Rust tests.
4. Add a separate Node-API adapter with bounded DTO validation and native smoke tests.
5. Add a Sheets-side bridge and tests for fallback behaviour and workbook preservation.
6. Run Linux, Windows and macOS native builds and packaged offline smoke tests.
7. Enable individual calculation capabilities only after parity tests pass.

No production dependency, Node-API export or customer-facing behaviour is approved by this proposal.
