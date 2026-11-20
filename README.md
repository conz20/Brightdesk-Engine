# Brightdesk Engine

Shared native and language-processing foundations for the private Brightdesk ecosystem.

## Current implementation

- `brightdesk-engine-core`: Rust resource-path safety primitives with regression tests.
- `brightdesk-language-engine`: local Hunspell 1.7.6 spelling checks and suggestions, plus ICU4X 2.4.0 locale-aware Unicode word segmentation.
- `brightdesk-language-native`: a shared N-API 8 adapter for Electron/Node.js.
- `vendor/hunspell`: pinned upstream Hunspell source submodule at commit `15faca15532b34db3106d50f162e5edc2503d6d6`.

The shared Rust language engine and Node-API adapter are present on `main`; implementation PR #1 was merged on 11 November 2026 at `b22b2986cda120814d77c9c6c38e556bb87b241e`. The merged implementation includes synthetic regression tests and a real English (Australia) dictionary compatibility test. The dictionary is test input only, not an approved customer language pack.

## Production status

**Production approval: NOT GRANTED.**

The Rust engine and Node-API adapter have been compiled and tested on the private self-hosted macOS ARM64 runner. The exact PR head passed Rust tests, formatting, Clippy, native Node-API build, synthetic-addon tests and the real English (Australia) compatibility test. A committed Cargo.lock is checked by the workflow. Windows, macOS Intel and Linux builds, Electron packaging, product integration, the official language-pack delivery service, dictionary licensing clearance, and complete online/offline/hybrid verification remain outstanding.

Do not describe dictionary support as available in any customer product until the corresponding pack and product integration has passed the release gates in [Shared Spelling Engine](docs/SHARED_SPELLING_ENGINE.md).

## Current main-branch evidence — 21 November 2026

The live default branch is `main` at `9278ca9b1591323550e3c384eac6d9f3cb770e61`. The Rust language engine, Node-API adapter, pinned Hunspell source and English (Australia) compatibility test are present in the main source tree. The implementation is on `main`; it is not waiting for the original implementation PR.

The current-main commit-status lookup returned no status contexts, and no exact-current-main workflow result was available in this check. Therefore this audit does **not** claim that the current main SHA has passed formatting, Clippy, Cargo tests, native addon compilation, Node smoke tests or runtime acceptance. The previously recorded PR #1 macOS success is historical evidence for its tested head, not a current-main pass.

The latest active engine PR, [PR #8](https://github.com/conz20/Brightdesk-Engine/pull/8), is open and draft at exact head `8f1b22085dfcf95e44679ffd9b0c747a339b89b9`. Its exact-head quality run [43572198389](https://github.com/conz20/Brightdesk-Engine/actions/runs/43572198389) was cancelled. No pass is claimed for that change. Windows, macOS Intel and Linux qualification, Electron packaging, ten-product integration and complete offline/online/hybrid verification remain outstanding.

## Ecosystem scope

This repository owns shared low-level Rust capabilities and versioned native interfaces. Product-specific UI and AI orchestration remain outside this repository.

Exactly ten customer products consume shared Brightdesk capabilities:

- [Brightdesk Pages](https://github.com/conz20/Brightdesk-Pages)
- [Brightdesk Sheets](https://github.com/conz20/Brightdesk-Sheets)
- [Brightdesk Decks](https://github.com/conz20/Brightdesk-Decks)
- [Brightdesk Notes](https://github.com/conz20/Brightdesk-Notes)
- [Brightdesk Database](https://github.com/conz20/Brightdesk-Database)
- [Brightdesk Forms](https://github.com/conz20/Brightdesk-Forms)
- [Brightdesk Lists](https://github.com/conz20/Brightdesk-Lists)
- [Brightdesk Planner](https://github.com/conz20/Brightdesk-Planner)
- [Brightdesk To Do](https://github.com/conz20/Brightdesk-To-Do)
- [Brightdesk Workspace](https://github.com/conz20/Brightdesk-Workspace)

[Brightdesk-AI](https://github.com/conz20/Brightdesk-AI) remains separate engineering infrastructure. This repository must not depend on AI availability at runtime.

## Development

Requirements: the pinned Rust 1.99.1 toolchain, Cargo, Node.js 24.22.2, a C++14-capable compiler and platform build tools.

```sh
git submodule update --init --recursive
node --test tests/hunspell-upstream-build.test.js
cargo fmt --all -- --check
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo build --package brightdesk-language-native --release --locked
```

The standard quality workflow runs automatically on the private self-hosted macOS ARM64 runner. It checks the pinned source, Rust workspace, native Node-API build and real English (Australia) dictionary. Windows x64 and Linux x64 qualification is kept in a separate manual workflow (`language-engine-cross-platform.yml`) with a Linux/Windows/both selector. See [Self-hosted runner setup from an Apple silicon Mac](docs/SELF_HOSTED_RUNNERS_MAC_UTM.md) for the free UTM emulation route and registration steps. No GitHub-hosted or paid runners are configured.

## Engineering requirements

- Preserve existing implementations until shared-engine parity is demonstrated.
- Use versioned interfaces and keep shared repositories independent of product repositories.
- Keep all customer spelling checks local; no document text is sent to an external spelling service.
- Permit customer internet access only for official Brightdesk product updates and approved Brightdesk language-pack delivery.
- Keep installed dictionaries usable offline.
- Do not distribute a dictionary unless its full redistribution terms and attribution are cleared.
- Keep the repositories private and do not add paid services or build infrastructure without separate approval.
- Do not merge integration changes, publish releases or tags automatically.

## Licensing

Brightdesk-owned source remains under the repository's declared MIT licence. Third-party software retains its original licence and notices. See [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
