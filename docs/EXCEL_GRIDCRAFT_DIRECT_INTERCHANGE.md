# Direct Microsoft Excel ↔ GridCraft XLSX adapter

**Status:** planned follow-on to the calculation-only adapter. No runtime API or product activation is included in Brightdesk Engine PR #27.
**Purpose:** provide the third, independent two-way edge in the Brightdesk Sheets / Excel / GridCraft topology.
**Initial format:** local .xlsx workbook packages.

## Peer connection

This adapter allows Excel and GridCraft to exchange workbook files directly, without a live Brightdesk Sheets session:

- Excel → GridCraft: Excel saves an .xlsx workbook; a local Engine byte-buffer API passes it to GridCraft's XLSX reader.
- GridCraft → Excel: GridCraft serializes its workbook model as an .xlsx package; Excel opens the generated file.

This is a peer-to-peer document interchange connection. It is not remote control of the Excel process, not a call to Microsoft's private Excel calculation engine, and not an online Office service. No Microsoft account, Microsoft 365, COM automation or cloud connection is required.

## Pinned source capability

GridCraft source is pinned to a13d6261ae6585032c7150415f3609950eda4cc7. Its gridcraft-xlsx crate provides public byte-oriented entry points:

- read_xlsx(bytes: &[u8]) reads XLSX package bytes into a GridCraft Workbook and ReadReport.
- write_xlsx(workbook: &Workbook) writes a GridCraft workbook to XLSX bytes.

The crate documentation states that these file-format entry points operate on byte slices and do not access the filesystem. The source APIs are confirmed by inspection, but the Brightdesk Engine calculation adapter does not currently depend on gridcraft-xlsx.

## Proposed Engine boundary

The follow-on adapter should expose Brightdesk-owned operations through the separate Node-API addon, for example:

- inspectXlsxWorkbook(bytes) → a versioned, bounded workbook summary plus read warnings;
- calculateXlsxWorkbook(bytes) → an explicit result object containing an XLSX byte buffer, calculation summary and read warnings;
- exportXlsxWorkbook(requestJson) → an XLSX byte buffer generated from a validated Brightdesk workbook DTO.

These names are proposals, not current exported functions. GridCraft model structs must remain private. The adapter should not accept filesystem paths or perform file I/O itself; the caller owns local file selection and saving.

## First proof scope

Use ordinary .xlsx files only. Initial checks should cover:

- multi-worksheet files and supported cross-sheet references;
- values, formulas, spreadsheet errors and blanks;
- Excel 1900 and 1904 date systems;
- basic arithmetic and SUM, AVERAGE, MIN, MAX, COUNT and COUNTA;
- number formats and a small selected set of styles and tables;
- open → calculate → export → reopen in both directions;
- malformed files, oversized packages, decompression limits, timeouts and worker failure.

Macro-enabled .xlsm, VBA, external links, Power Query/data connections, embedded scripts and unsupported formula families remain excluded from this first proof. Do not execute workbook-provided code.

## Dependency and qualification gates

1. Add gridcraft-xlsx only after reviewing its complete transitive dependency graph, Cargo.lock changes, source provenance, third-party notices and licences.
2. Build the selected GridCraft crate closure with the approved Rust 1.100.1 toolchain and the pinned GridCraft source. Do not assume the current seven-crate calculation set already includes the XLSX parser/writer.
3. Add Rust tests for read/write round trips, preserved workbook fields, parser warnings, malformed files and resource limits.
4. Add Node-API tests for bounded byte input/output, malformed buffers, errors and no filesystem/network access.
5. Use ExcelJS-generated files as automated fixtures and perform final manual open/save checks using actual Microsoft Excel. ExcelJS passing tests are not proof of Microsoft Excel application compatibility.
6. Complete offline package smoke tests on Windows, macOS and Linux before enabling any packaged feature.

## Relation to the current PR

Brightdesk Engine PR #27 remains the bounded in-memory calculation API and Node-API adapter. This document records the additional pairwise XLSX connector needed to complete the full three-way topology; it does not claim that connector is implemented or production-approved.
