# Craft libraries: Brightdesk adoption matrix

**Review date:** 19 December 2026  
**Upstream:** `storytold/craft-libs`  
**Reviewed revision:** `524911287259e875484cfe4debb8f7c0f86c6c24`  
**Scope:** the 29 Brightdesk repositories only. The separate Hide Gemini repository is out of scope.

This matrix records what should be reused, what is already present, and what must remain excluded. It is deliberately not a blanket import of the 265-crate upstream workspace.

## Findings and decisions

| Upstream component | Brightdesk owner | Observed state | Decision |
| --- | --- | --- | --- |
| `craft-cfb`, `craft-drawingml`, `craft-opc`, `craft-pptx`, `craft-xml`, `craft-zip` | Brightdesk Decks | Six local source crates are already pinned and patched into the DeckCraft native adapter. Their source integrity is tested; the adapter documents the local PPTX import/export boundary. | Already adopted selectively. Do not replace the six-crate snapshot until a source-hash, API, licence and round-trip review proves a newer revision is safe. |
| `craft-csv` | Brightdesk Engine / Sheets | Engine already exposes bounded CSV/TSV decoding, delimiter sniffing, record parsing and field quoting. It also has shared spreadsheet values/references. Sheets has its own SYLK importer and existing file-service limits. | Do not add a duplicate crate. Compare future upstream changes against the Brightdesk API and tests before selectively porting any missing behaviour. |
| `craft-sheet`, `craft-xlsx` and their package-format dependencies | Brightdesk Sheets | A GridCraft source snapshot is present, but its own README explicitly says it is not connected to the Electron runtime. The current product keeps its existing workbook model and XLSX file-service path. | Not production-integrated. Keep existing file behaviour until a separate adapter proves compatibility, bounded parsing, security and round-trip parity. The GridCraft source snapshot is not proof of a working calculation engine. |
| `craft-asr` | Brightdesk Voice | Voice currently has provider-neutral recognition contracts and a bounded audio pipeline, but no production recognizer or approved model weights. Upstream ASR has optional Candle inference and a separate optional model-download feature. | Candidate only. Review model and code licensing, model provenance, offline packaging, supported languages, resource limits and recognition quality before adoption. Do not enable network downloads or claim dictation works. |
| `craft-audio`, `craft-audio-dsp` | Brightdesk Voice | Voice has its own bounded PCM, resampling, capture and worker primitives. Upstream audio is a much broader multi-codec file I/O package with optional encoders/decoders. | No blanket adoption. Evaluate only an exact codec or DSP gap; review each codec's licence and patent/redistribution implications before shipping. |
| `craft-font-catalog`, `craft-font-info`, `craft-font-store`, `craft-font-subset` | Brightdesk Fonts | Brightdesk-Fonts already owns its font catalogue, exact-source provenance, licence checks, hashes, offline packs and installed-font recognition. | Avoid a second font store or catalogue. Revisit only for a measured missing capability with compatible licence and data provenance. |
| `craft-atomic` | Brightdesk Engine / product storage | Engine has bounded local-file inspection/read helpers; product repositories also have Electron storage durability code. Neither is the same as this cross-platform staged-write/atomic-replace implementation. | Worth a dedicated proof of concept for explicit local file saves. Do not silently replace existing product persistence. Require failure-injection tests, permissions/ACL review and Windows/macOS/Linux qualification. |
| `craft-platform`, `craft-dialogs`, `craft-quit` | Brightdesk desktop shell | These components are coupled to upstream Craft host/egui abstractions and platform dependencies. Brightdesk products use Electron and their own shell. | Exclude from product runtime unless a small platform-neutral component can be separated without importing the upstream UI/host stack. |
| `craft-update`, cloud, account, telemetry, MCP, automation and upstream app/UI crates | Suite / product owners | These cross upstream service, account, UI, updater or agent boundaries that are not Brightdesk product requirements. | Excluded. Do not add these as runtime dependencies. |
| `craft-pdf` and PDF conversion paths | Product owners | Brightdesk's product scope excludes PDF conversion. | Excluded. |

## Integration order

1. **Keep the verified Decks subset stable.** Its existing source pin is older than the reviewed upstream revision; update only after compatibility and source-integrity checks.
2. **Do not duplicate shared CSV primitives.** Engine already supplies the common parser surface. Any port must be driven by a failing Brightdesk requirement/test.
3. **Treat Sheets calculation and XLSX as separate projects.** The GridCraft vendor snapshot is research/source material, not an integrated engine. A calculation-only adapter and a file-format adapter need separate dependency, safety and parity gates.
4. **Evaluate Voice ASR only after licensing and model approval.** A source crate alone does not provide a shippable recognizer or licensed model weights.
5. **Evaluate atomic file replacement as a focused shared-engine capability.** It is the strongest cross-product candidate, but it must be wired into the actual product file-save paths and tested under injected failures before being called integrated.
6. **Keep Fonts as the single source of truth.** Do not introduce a second font catalogue/store into product apps.

## Completion criteria

A component is not “integrated” merely because its source exists in a vendor folder, its manifest mentions it, or a design document proposes it. Mark it integrated only when all of the following are true:

- the exact source revision, licence and transitive dependencies are reviewed and recorded;
- Brightdesk-owned adapter code is connected to the real product runtime;
- bounded input/output, local-only behaviour and error handling are tested;
- existing files and customer data remain backward-compatible;
- focused tests pass, including failure and malformed-input cases;
- the relevant product CI and supported desktop packaging checks pass;
- customer-facing documentation describes only the verified behaviour.

## Current honest status

- **Verified adopted:** six Craft crates in Brightdesk Decks, with a local adapter and source-integrity checks.
- **Already covered without a new import:** common CSV/TSV parsing and spreadsheet vocabulary in Brightdesk Engine.
- **Present but not runtime-integrated:** GridCraft source snapshot in Brightdesk Sheets.
- **Candidate, not integrated:** ASR/audio capabilities for Brightdesk Voice and atomic file replacement for shared local saves.
- **Not approved:** wholesale 265-crate import, upstream egui/desktop host, cloud/account/telemetry/MCP/updater dependencies, and PDF conversion.

This matrix is an engineering review, not a claim that every Brightdesk product is already connected to every shared library.
