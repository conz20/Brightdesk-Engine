# craft-libs portfolio audit

**Reviewed:** 18 December 2026  
**Upstream:** [storytold/craft-libs](https://github.com/storytold/craft-libs)  
**Upstream revision inspected:** `524911287259e875484cfe4debb8f7c0f86c6c24`  
**Purpose:** Record where craft-libs code is already used in Brightdesk, what was selected for the shared engine, and why the remaining upstream workspace is not copied wholesale.

This is a focused technical audit of the relevant Engine, Decks, Pages and Sheets integrations. It is not a claim that every source file in all 29 Brightdesk repositories has received a line-by-line review.

## Decision summary

| Brightdesk area | What is present | Decision |
| --- | --- | --- |
| **Brightdesk Engine** | Selected spreadsheet vocabulary from `craft-sheet` and selected delimited-text decoding/parsing code from `craft-csv` are in `brightdesk-engine-core`. | Keep the small, dependency-free shared primitives. They are not a workbook engine and are not yet exposed through a product-facing native interface. |
| **Brightdesk Decks** | The local DeckCraft PPTX adapter already uses six copied Craft crates: `craft-cfb`, `craft-drawingml`, `craft-opc`, `craft-pptx`, `craft-xml` and `craft-zip`. | Keep the exact compatibility pin and its source-integrity test. Do not upgrade these files independently of the matching DeckCraft dependency. |
| **Brightdesk Pages** | The WordCraft integration research documents a `craft-web-host` bridge source pin, but the embedded WordCraft web application and a buildable local host integration are not present as a completed runtime feature. | Research only. Do not add an incomplete web host or WordCraft UI bundle to the product. |
| **Brightdesk Sheets** | Sheets contains a GridCraft source snapshot and a staged integration plan. Its current workbook model, formula handling and file service remain Brightdesk-owned. | Do not duplicate GridCraft's application or format engines in the shared Engine. The calculation/model pilot and product adapter remain separate work. |

## Source revision checks

### Shared spreadsheet and delimited-text primitives

Brightdesk Engine imported its selected source from craft-libs revision `709531f89e16255c32fa5db2ebcf222e29f9d75b`. The upstream `main` revision inspected for this audit is 32 commits ahead. The Git tree comparison found no changed files under the selected `crates/sheet/` and `crates/csv/` source paths between those revisions. The existing import therefore does not need a source refresh for those modules at this review point.

The Engine copy includes the spreadsheet vocabulary and the selected CSV/text decode, delimiter-detection, record-parsing and quoting functions. The upstream CSV crate's separate SYLK reader is not part of the imported module. The CSV parser retains the product-owned size/dimension responsibility: consumers must enforce file and cell limits before accepting imported data.

### Decks compatibility snapshot

Brightdesk Decks pins 80 tracked source files across six Craft support crates at `82ae5969349f2f70175011e01983eea32e4ae905`. Its `UPSTREAM.json` records source blob IDs, the original manifests, notices and local manifest adaptations. Its source-integrity test checks that the vendored files continue to match that historical pin.

Compared with the inspected current upstream tree, 56 of those 80 tracked files are unchanged and 24 have changed; none of the tracked paths are missing. This is evidence of upstream drift, not evidence that a newer revision is API-compatible. Decks pins DeckCraft separately at `720c81d951b5e74f4c3d547334a27fc89d952405` and patches the six Craft packages to local copies. Updating only the Craft files would risk breaking the paired DeckCraft source. Keep the existing pin until the entire DeckCraft/Craft dependency set is upgraded and qualified together.

## Why the remaining crates are not copied

- **Complete DOCX, XLSX, PPTX, ODS and RTF engines:** these overlap with the product-specific Pages, Sheets and Decks source stacks and carry larger dependency graphs. A copy without a tested adapter and file-round-trip parity would create duplicate engines, not a finished product feature.
- **ZIP, XML and package infrastructure:** selected ZIP/XML packages already exist in the Decks adapter where its PPTX path needs them. Their security limits and dependency graph must be reviewed for each additional consumer rather than added to the shared Engine by default.
- **SYLK:** the upstream CSV package includes a SYLK reader, but it was deliberately not imported. A Brightdesk Sheets feature would need bounded parsing within Sheets' 50 MB file and 250,000-cell limits, R1C1 formula conversion, fidelity warnings and import tests. The upstream reader's own file-size limit is 512 MB, which is not suitable as a direct Brightdesk product limit.
- **Font catalog/store:** font discovery and redistribution belong in Brightdesk Fonts. Upstream font catalog code is not a reason to copy font binaries or change approved font licensing.
- **Theme and UI crates:** Brightdesk's own design system and Electron interfaces remain authoritative. Upstream UI, application shell, theme editor and artwork are not adopted.
- **Cloud, account, AI, MCP, automation, updater and hosted services:** these conflict with Brightdesk's local-first, no-account, no-hosted-AI and no-telemetry commitments, or belong to optional internal tooling rather than product runtime.
- **PDF-related crates:** no PDF conversion or PDF processing is added by this integration.

The `craft-atomic` crate was not adopted. Its cross-platform file-system behaviour has not passed a Brightdesk-specific safety and platform review; the existing Brightdesk local-file safeguards remain in place.

## Licensing and notices

The Engine import retains both upstream MIT and Apache-2.0 licence texts and records source provenance. The Decks local subset retains its chosen MIT licence, NOTICE, attribution and original source manifests. These records cover the selected code only; they do not grant approval to redistribute unrelated upstream assets, test fixtures, fonts or transitive dependencies.

## Verification evidence

The Engine main revision `66a4c2b00da6e2c3361c61d44040498a121c2929` passed the recorded GitHub Actions run [50292564031](https://github.com/conz20/Brightdesk-Engine/actions/runs/50292564031). That run verified the Rust workspace tests, formatting, Clippy, native language addon build and Node native-addon tests on its configured GitHub-hosted Linux runner. It did not prove product UI adoption, Windows/macOS Intel product packaging or installer acceptance.

Decks documents a native CI path for Linux, Windows and macOS and includes a source-integrity test. This audit did not re-run Decks CI, a product installer workflow or a cross-platform desktop acceptance pass.

## Completion status and next gates

**The selected craft-libs source work is in Brightdesk, but the full product integration is not complete.**

Completed:
- shared spreadsheet primitives and selected CSV/text helpers are committed to Brightdesk Engine;
- Decks' six-crate local Craft subset is already connected to its local PPTX workflow;
- source pins, attribution and applicable licence texts are recorded.

Still required before the affected capabilities can be called fully integrated:
1. expose only the required Engine functionality through a separate, bounded, versioned native interface; do not couple spreadsheet processing to the spelling engine;
2. add a Brightdesk Sheets mapping layer and prove formula, stored-workbook, save/reopen and XLSX round-trip parity before enabling any new calculation path;
3. for Pages' proposed embedded WordCraft host, restore and review the complete required local source, remove or isolate the upstream PDF dependency, prove the Electron transport and offline packaging, and pass platform and accessibility tests;
4. qualify the paired DeckCraft/Craft revision as a unit before changing its historical source pin;
5. run product-specific Windows, macOS and Linux package/install/upgrade/uninstall checks before any production-ready claim.

Until these gates pass, the Engine modules are reusable shared primitives, not a newly delivered customer-facing Sheets or Pages feature. No product source or release behaviour is silently changed by this audit.
