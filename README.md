# Brightdesk Engine

> **Portfolio contract:** This repository follows the [Brightdesk Portfolio Charter](https://github.com/conz20/Brightdesk-suite/blob/main/docs/architecture/BRIGHTDESK_PORTFOLIO_CHARTER.md) alongside its repository-specific requirements.


Shared native and language-processing foundations for the private Brightdesk ecosystem.

## Current implementation

- `brightdesk-engine-core`: Rust resource-path safety primitives, MIME-to-extension mapping, shared spreadsheet references/ranges/values/styles, and local delimited-text decoding, delimiter detection, bounded record parsing and field quoting. These shared primitives do not themselves read/write workbook files or calculate formulas.
- `brightdesk-language-engine`: local Hunspell 1.7.6 spelling checks and suggestions, plus ICU4X 2.4.0 locale-aware Unicode word segmentation.
- `brightdesk-language-native`: a shared N-API 8 adapter for Electron/Node.js.
- `brightdesk-spreadsheet-engine`: a draft, versioned Brightdesk calculation API over selected crates from the pinned GridCraft source; GridCraft types remain behind the Brightdesk wrapper.
- `brightdesk-spreadsheet-native`: a separate N-API 8 adapter for local spreadsheet calculations; it does not replace or share the spelling addon.
- `vendor/upstream/gridcraft`: pinned source revision `a13d6261ae6585032c7150415f3609950eda4cc7`, used only by the selected calculation wrapper. The upstream application UI, updater, CLI, web app and MCP surface are not customer-runtime dependencies.
- `vendor/hunspell`: pinned upstream Hunspell source submodule at commit `15faca15532b34db3106d50f162e5edc2503d6d6`.

The shared Rust language engine and Node-API adapter are present on `main`. The GitHub-hosted Linux quality workflow has passed formatting, workspace tests, Clippy, the native Node-API build and a real English (Australia) dictionary compatibility test. That dictionary is test input only, not an approved customer language pack.

## Production status

**Production approval: NOT GRANTED.**

The Rust engine and Node-API adapter pass the GitHub-hosted Linux x64 quality workflow, including Rust tests, formatting, Clippy, native Node-API build, synthetic-addon tests and the real English (Australia) compatibility test. A committed Cargo.lock is checked by the workflow. Windows x64 and macOS Intel/universal qualification, Electron packaging, product integration, the official language-pack delivery service, dictionary licensing clearance, and complete online/offline/hybrid verification remain outstanding.

Do not describe dictionary support as available in any customer product until the corresponding pack and product integration has passed the release gates in [Shared Spelling Engine](docs/SHARED_SPELLING_ENGINE.md).

The spreadsheet calculation API is a separate **draft integration**, not production-approved. The current branch adds a Brightdesk-owned versioned calculation DTO and separate Node-API adapter, while the matching [Brightdesk Sheets bridge PR #88](https://github.com/conz20/Brightdesk-Sheets/pull/88) keeps native execution disabled in packaged builds and retains the existing JavaScript calculation path. GitHub-hosted runner allocation has failed on Ubuntu 24.04, Ubuntu 22.04 and Windows-latest. The Windows-latest diagnostic attempt in run #216 (`49224085003`) also failed before runner assignment (`runner_id: 0`, no runner name and no steps). This is a runner-allocation failure, not a Rust compile or test result; no spreadsheet-engine compilation, tests, formatting or Clippy result is claimed for this branch. The experimental API now caps workbooks at 512 formula cells, 65,536 combined UTF-16 formula-source units, 1,000,000 total referenced worksheet cells and 250,000 cells in any one formula range before GridCraft recalculation. It admits only arithmetic and the six current Brightdesk aggregate functions, rejecting whole-row/whole-column references, dynamic arrays, names, structured references, lambdas and unsupported operators. The matching Sheets client applies the same limits and conservative syntax checks before sending requests. The pinned GridCraft evaluator also has a deterministic per-formula work ceiling of 268,435,456 work units (`16 × MAX_CELLS`, where `MAX_CELLS` is 16,000,000), plus a 400-level evaluation-depth guard and a 256-level parser nesting limit. Each formula evaluation receives its own evaluator budget, so this is not a shared workbook-wide operation budget. Brightdesk Sheets additionally enforces a 120-second wall-clock request timeout by terminating the isolated Electron utility-process worker; the host tests cover this hard-stop path. That timeout is not cooperative Rust cancellation, and a timed-out worker is marked unavailable for the remainder of the app session. A stricter shared workbook-wide work budget and supported-platform performance evidence remain production gates. Formula parity, complete third-party licence/notice review, and Linux/Windows/macOS native builds remain required before activation. See the [implemented spreadsheet integration contract](docs/SPREADSHEET_ENGINE_INTEGRATION_CONTRACT.md) for the actual API fields, limits and rollout gates.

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

Requirements: the pinned Rust 1.100.1 toolchain, Cargo, Node.js 26.14.0 LTS, a C++14-capable compiler and platform build tools.

```sh
git submodule update --init --recursive
node --test tests/hunspell-upstream-build.test.js
cargo generate-lockfile
cargo fmt --all -- --check
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo build --package brightdesk-language-native --release --locked
cargo build --package brightdesk-spreadsheet-native --release --locked
node scripts/run-spreadsheet-native-addon-tests.js
```

The routine quality workflow currently uses the GitHub-hosted Windows runner as an alternate runner-pool diagnostic after Ubuntu 24.04 and Ubuntu 22.04 could not allocate runners. The separate manual qualification workflow (`language-engine-cross-platform.yml`) retains Linux x64 on Ubuntu 24.04 and Windows x64 on `windows-latest`, with a Linux/Windows/both selector. These workflows are intended to check the pinned source, Rust workspace, native Node-API builds and the real English (Australia) dictionary, but the current runner-allocation failure means no current spreadsheet native build result is available. Routine checks do not depend on the owner's Mac or a private self-hosted runner.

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
