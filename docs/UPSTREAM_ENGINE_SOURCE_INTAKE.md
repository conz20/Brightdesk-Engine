# Pinned upstream source intake — Brightdesk Engine

**Snapshot date:** 12 December 2026  
**Purpose:** preserve reproducible access to the three open-source document/workbook/presentation engine codebases for evaluation and selective reuse.

## Source pins

| Component | Upstream | Exact commit | Declared source licence | Brightdesk target |
|---|---|---|---|---|
| WordCraft | https://github.com/storytold/wordcraft | 286aa144262585486645b852ae64dd36ece6478b | MIT OR Apache-2.0 | Pages |
| GridCraft | https://github.com/storytold/gridcraft | a13d6261ae6585032c7150415f3609950eda4cc7 | MIT OR Apache-2.0 | Sheets |
| DeckCraft | https://github.com/storytold/deckcraft | 720c81d951b5e74f4c3d547334a27fc89d952405 | MIT OR Apache-2.0 | Decks |

## Checkout

These repositories are pinned as Git submodules under `vendor/upstream/`. Clone or initialise with:

```sh
git submodule update --init --recursive
```

The submodule gitlinks pin exact upstream commits; they do not silently follow upstream main.

## Important status

- This is a source intake and reproducibility step, **not a completed product integration**.
- The upstream trees are preserved intact as separate repositories, including their own licence and notice files. Do not remove or rewrite those notices.
- Before copying individual files into Brightdesk-owned crates, inspect the exact file-level notices and all transitive Cargo/npm dependencies.
- WordCraft, GridCraft and DeckCraft depend on shared `storytold/craft-libs` crates at pinned revisions. Initialise recursive submodules and inspect Cargo metadata before attempting a build.
- Do not copy ArtCraft/Storytold logos, names, icons, fonts, screenshots, templates or other brand assets into customer products. The code licence does not grant trademarks or separately licensed assets.
- Do not add upstream cloud services, telemetry, accounts, sync, remote document processing or network dependencies to Brightdesk customer runtime.
- Brightdesk Engine currently has no production approval for these document, spreadsheet or presentation engines. No Cargo workspace members or Node-API exports are added by this intake change.
- The product repositories remain the owners of their own UI, product workflows and branding. The future shared engine API must be versioned and opt-in.

## Next technical gates

1. Inventory the three pinned Cargo workspaces, crate manifests, feature flags, native dependencies and recursive submodules.
2. Produce a crate-level dependency/licence matrix, including `craft-libs` revisions and every bundled asset package.
3. Select the smallest useful engine-only crate sets for Pages, Sheets and Decks; do not import upstream application UI wholesale.
4. Reconcile those crate sets with Brightdesk Engine's current Rust toolchain, safety lints and Node-API boundary.
5. Add Brightdesk-owned adapter tests before enabling a crate or changing any product dependency.
6. Integrate one product at a time behind an explicit capability flag; preserve existing functionality until parity is demonstrated.
7. Verify offline packaging and Windows, macOS and Linux builds on GitHub-hosted runners before any production approval.

## Source history

The commits above were resolved from each upstream repository's `HEAD` on 12 December 2026. Re-resolve and review before updating these pins.


## Supplied GridCraft 0.20.0 release archive

**Reviewed:** 14 December 2026

A supplied `gridcraft-0.20.0.zip` was checked against upstream. Its archive comment and GitHub commit record identify GridCraft release commit `fc9fd456b70041e7beced6d295085b83349c3ea3`, dated 29 November 2026. It is a separate release snapshot, not the exact source revision currently pinned in this repository.

The current submodule pin remains `a13d6261ae6585032c7150415f3609950eda4cc7` (upstream `main`, 12 December 2026). GitHub reports the two histories as diverged, so the release ZIP must not silently replace or be overlaid onto the pinned submodule. The Sheets source-intake PR already preserves the pinned `a13d...` source tree, with its own original licence texts and notices. No duplicate archive or second GridCraft source tree is added here.

## Rust minimum version alignment

The Brightdesk Engine workspace minimum is raised to **Rust 1.95** for this branch because the pinned GridCraft source workspace declares Rust 1.95 and edition 2024. The repository's pinned toolchain remains Rust 1.100.1, which is above this minimum. This makes the workspace package metadata accurately describe the minimum required by the new spreadsheet-engine dependency; it does not change the approved toolchain or enable native calculation in customer builds.

## Proposed GridCraft integration boundary in Brightdesk Engine

The intended location for future reusable spreadsheet functionality is a new Brightdesk-owned Rust engine crate in this repository, with a separate native adapter, for example:

- `brightdesk-spreadsheet-engine`: the Brightdesk-owned API and workbook/calculation boundary. The initial source evaluation may include only `gridcraft-core`, `gridcraft-formula`, `gridcraft-functions`, `gridcraft-numfmt`, `gridcraft-math`, `gridcraft-model` and `gridcraft-calc`.
- `brightdesk-spreadsheet-native`: a separately versioned Node-API interface for the spreadsheet engine. It must not be folded into the language/spelling adapter or expose upstream types directly as a permanent Brightdesk contract.

The seven upstream crates are candidates, not approved dependencies. Before adding them to the Cargo workspace, prove the minimal dependency graph contains no unapproved Git dependencies, inspect transitive licences and data fixtures, build and test the selected crates under the pinned Brightdesk toolchain, and add Brightdesk-owned input-boundary and semantic-parity tests.

Keep later work separate:

- `gridcraft-xlsx` and its format dependencies require a distinct supply-chain, file-security and interoperability review.
- `gridcraft-chart` can be assessed after the workbook/model boundary is stable.
- The upstream egui UI, desktop/web applications, CLI, MCP/agent control, sandbox, updater, PDF writer and packaging workflows are not part of the first Engine integration. Brightdesk product UI, printing, file delivery and release policy remain owned by their existing repositories.

The draft spreadsheet engine/native crates are now workspace members in this integration branch. This source integration is not production approval. Production approval remains **NOT GRANTED** until the full compile, semantic, offline, privacy, resource-limit and cross-platform gates pass.
