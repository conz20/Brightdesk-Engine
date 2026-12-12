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
