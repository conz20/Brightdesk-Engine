# Brightdesk Engine

Shared native and language-processing foundations for the private Brightdesk ecosystem.

## Current implementation

- `brightdesk-engine-core`: Rust resource-path safety primitives with regression tests.
- `brightdesk-language-engine`: local Hunspell 1.7.6 spelling checks and suggestions, plus ICU4X 2.4.0 locale-aware Unicode word segmentation.
- `brightdesk-language-native`: a shared N-API 8 adapter for Electron/Node.js.
- `vendor/hunspell`: pinned upstream Hunspell source submodule at commit `15faca15532b34db3106d50f162e5edc2503d6d6`.

The shared Rust language engine and Node-API adapter are implemented on the open pull request branch. The branch now includes both synthetic regression tests and a real English (Australia) dictionary compatibility test. The dictionary is test input only, not an approved customer language pack.

## Production status

**Production approval: NOT GRANTED.**

The Rust engine and Node-API adapter have been compiled and tested on the private self-hosted macOS ARM64 runner. The exact PR head passed Rust tests, formatting, Clippy, native Node-API build, synthetic-addon tests and the real English (Australia) compatibility test. A committed Cargo.lock is checked by the workflow. Windows, macOS Intel and Linux builds, Electron packaging, product integration, the official language-pack delivery service, dictionary licensing clearance, and complete online/offline/hybrid verification remain outstanding.

Do not describe dictionary support as available in any customer product until the corresponding pack and product integration has passed the release gates in [Shared Spelling Engine](docs/SHARED_SPELLING_ENGINE.md).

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
cargo generate-lockfile
cargo fmt --all -- --check
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo build --package brightdesk-language-native --release --locked
```

The quality workflow now targets private self-hosted macOS ARM64, Windows x64 and Linux x64 runners. Portable workflow [#43210060539](https://github.com/conz20/Brightdesk-Engine/actions/runs/43210060539) passed on macOS ARM64, including pinned source retrieval, OS-specific path mapping, Rust formatting/tests/Clippy, native Node-API build, synthetic addon tests and the real en-AU dictionary test. The Windows and Linux jobs have now been added using the same self-hosted runner labels as Brightdesk Suite's installer workflow; their first native build results are still pending. The platform helper includes macOS Intel filename/path handling, but an Intel Mac runner has not been added. No GitHub-hosted or paid runners are configured. See [Shared Spelling Engine](docs/SHARED_SPELLING_ENGINE.md) for the exact test commands and remaining production approval gates.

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
