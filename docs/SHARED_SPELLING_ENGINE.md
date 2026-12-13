# Brightdesk shared spelling engine

**Implementation status: in progress. Production approval: not granted.**

This document records the implementation contract for the shared spelling engine. It distinguishes source code that now exists from integrations and evidence that are still outstanding.

## Source components

The shared Rust workspace contains:

- `brightdesk-engine-core`: platform-neutral resource-path validation.
- `brightdesk-language-engine`: the local spelling and word-segmentation engine.
- `brightdesk-language-native`: a Node-API wrapper exposing the shared Rust engine to Electron/Node.js.

The language engine currently pins:

| Component | Pinned version | Purpose |
|---|---:|---|
| Hunspell | 1.7.6 | Hunspell affix rules, spelling checks and suggestions |
| ICU4X `icu_segmenter` | 2.4.0 | Unicode word segmentation and complex-script models |
| ICU4X `icu_locale_core` | 2.4.0 | BCP 47 language identifier parsing for locale-aware segmentation |
| Rust `cc` build helper | 1.11.1 | Compiles the pinned Hunspell C++ source |

Hunspell is included as a Git submodule at the immutable upstream commit `15faca15532b34db3106d50f162e5edc2503d6d6`. The submodule must be checked out recursively before building.

## Local engine interface

The current Rust library provides:

- `SpellChecker::open(aff_path, dic_path)`: open a local Hunspell pair after the pack manager has verified its integrity and licence status.
- `SpellChecker::check_word(word)`: check a single UTF-8 word.
- `SpellChecker::suggest(word)`: return a bounded list of suggestions.
- `SpellChecker::check_text(text)`: use invariant segmentation when a document language is not yet known.
- `SpellChecker::check_text_for_locale(locale, text)`: use the document's BCP 47 language tag, ICU4X segmentation and local Hunspell spelling rules.
- `segment_words(text)` and `segment_words_for_locale(text, locale)`: ICU4X word segmentation with compiled complex-script data, with an optional language hint.

The current input limits are deliberate safety bounds: 200 KB per text input, 512 UTF-8 bytes per word, 8 MB per affix file, 60 MB per dictionary file, and at most ten suggestions returned to a caller.

Hunspell is invoked through a narrow C API. Each handle is owned by the Rust wrapper and access is serialised. Native handles are released through RAII. The library contains no network client, telemetry, updater, account, cloud spelling service or remote document processing.

## Dictionary encoding

The current engine accepts UTF-8 dictionaries only. It checks Hunspell's loaded dictionary encoding and rejects other encodings rather than silently producing incorrect spelling results.

The official language-pack build pipeline must therefore convert a source dictionary to UTF-8 only where its source terms permit that transformation, retain the original files and notices as required, record the transformation, and run compatibility tests against the resulting pack. A dictionary that cannot be safely converted remains unavailable.

## Resource and security boundary

The engine rejects dictionary files that are not regular files, rejects symbolic-link files, enforces size and extension limits both from filesystem metadata and while streaming UTF-8 validation, canonicalises the paths, and requires both files to belong to the same directory.

These checks are defence in depth, not a replacement for the language-pack installer. The installer must verify the full signed or otherwise authenticated Brightdesk manifest, SHA-256 hashes, pack identity, source revision, licence notices and extraction destination before exposing a dictionary to this library. Archive extraction must be symlink-safe and must enforce containment beneath the private Brightdesk resource directory.

The engine intentionally does not download dictionaries. Online and hybrid delivery belongs to the official Brightdesk pack service. Offline spelling must continue using locally installed, verified resources.

## Build

Requirements:

- Rust toolchain 1.99.1, pinned in `rust-toolchain.toml` (the crate's declared minimum remains Rust 1.88).
- Cargo.
- A C++14-capable compiler and platform build tools.
- Initialised Hunspell submodule.

From the repository root:

```sh
git submodule update --init --recursive
cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

The automatic quality workflow runs on the private self-hosted macOS ARM64 runner. It verifies the pinned Node.js/Rust toolchains, committed Cargo.lock and Hunspell submodule, fetches the pinned en-AU source, runs path/fixture tests, formats/tests/lints the Rust workspace, builds the Node-API crate, and loads the `.node` module for synthetic and real-dictionary tests. Windows x64 and Linux x64 qualification is defined in the separate manual-only `.github/workflows/language-engine-cross-platform.yml` workflow. It runs the same native test sequence on private self-hosted runners with labels `[self-hosted, Windows, X64]` and `[self-hosted, Linux, X64]`. Each runner must be installed and registered specifically to this Engine repository; matching labels in Brightdesk Suite do not share runner machines with this personal repository. The Windows/Linux workflow must not be dispatched until both runner machines are available. No GitHub-hosted or paid runners have been added. The macOS ARM64 implementation passed run [#43211702876](https://github.com/conz20/Brightdesk-Engine/actions/runs/43211702876). The helper includes macOS Intel filename/path mapping, but there is no Intel Mac job. See [Self-hosted runner setup from an Apple silicon Mac](SELF_HOSTED_RUNNERS_MAC_UTM.md) for the optional UTM-based x64 test route. The manual workflow lets you select Linux, Windows or both so an unavailable OS does not leave the other OS queued.

Portable commands used by the workflow:

```sh
node scripts/verify-build-prerequisites.js
node --test tests/hunspell-upstream-build.test.js
node --test tests/native-addon-platform.test.js
node scripts/fetch-pinned-en-au-dictionary.js
cargo fmt --all -- --check
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo build --package brightdesk-language-native --release --locked
node scripts/run-native-addon-tests.js
```

The final command expects the pinned dictionary fetch directory created under `RUNNER_TEMP`. Run these on each target OS with the required native C++ build tools to produce actual platform evidence.

## Node-API adapter

The `brightdesk-language-native` crate exposes the shared implementation through Node-API (N-API 8):

- `engineInfo()`: reports the pinned engine versions and that the engine processes data locally without network access.
- `new NativeSpellChecker(affPath, dicPath)`: opens one installed UTF-8 language pack.
- `checkWord(word)`: returns the local spelling result.
- `suggest(word)`: returns spelling suggestions.
- `checkText(locale, text)`: uses the document's BCP 47 language tag and returns spelling issues with UTF-8 byte offsets.

This is the adapter source, not a packaged binary. It has been compiled and loaded by Node.js in the private macOS ARM64 quality workflow. It has not yet been packaged into Electron, included in installers, or integrated into the ten product repositories. Those are separate release gates.

## Tests currently authored

The new language-engine crate contains tests for:

- Latin segmentation and token offsets.
- Japanese and Thai complex-script segmentation with and without a locale hint.
- BCP 47 locale validation and rejection of unsupported legacy underscore separators.
- Bounded text input.
- Loading a small synthetic UTF-8 Hunspell dictionary.
- Inflection, accented words, misspelling detection and suggestions.
- Spelling issue offsets after multi-byte UTF-8 text.

The synthetic dictionary is a test fixture, not a customer language pack. The Rust tests and Node-API smoke tests passed on the private macOS ARM64 runner. A separate native-addon test also passed with the real English (Australia) dictionary from `wooorm/dictionaries` commit `8cfea406b505e4d7df52d5a19bce525df98c54ab`, after verifying the exact affix and word-list Git blob IDs. It checks Australian roots and inflections, rejects common US alternatives, and exercises locale-aware `checkText('en-AU', ...)`. This is a one-platform compatibility result only: it is not legal clearance, Windows/macOS Intel/Linux qualification, product integration, or customer release approval.

## Licensing

The pinned Hunspell source carries its upstream tri-license notice (MPL 1.1, GPL 2.0 or later, or LGPL 2.1 or later). The MPL 1.1 distribution route is the option being evaluated for Brightdesk, subject to legal review. The source notices and the complete applicable licence text must remain available to recipients. Distribution must also meet any source-code availability and notice obligations for the covered Hunspell files.

No legal clearance is claimed here. The final release process must include the exact Hunspell source revision, its licence text, copyright notices, modifications (if any), and the source-access method. The engine cannot be released until that review is completed.

## Production approval gates still outstanding

1. Keep the committed `Cargo.lock` synchronized with reviewed dependency changes. Regenerate it only when Cargo manifests change, using the pinned Rust toolchain; review the lockfile diff and run all normal validation with `--locked`. Generate and review the complete package-by-package transitive licence inventory from the exact committed lockfile before distribution.
2. Compile and test the engine with the pinned upstream Hunspell source on Windows, macOS (Intel and Apple Silicon) and Linux.
3. Run the actual synthetic fixture tests and security tests on all supported targets.
4. Extend real-dictionary compatibility testing to Windows, macOS Intel and Linux; qualify each candidate using its exact source files, locale, encoding, licence and attribution evidence.
5. Build only legally cleared language packs; verify manifests and every asset hash.
6. Implement official Brightdesk-only catalogue and pack delivery, with atomic installation and offline fallback.
7. Add the versioned Node-API boundary and wire the same shared engine into all ten products.
8. Run integration, regression, security, accessibility and offline/online/hybrid tests for the complete product set.
9. Verify installer inclusion and native loading on all three operating systems.
10. Complete legal review and record release evidence against the exact commit.

A repository commit, a workflow definition, a successful test on one platform, a successful test of a synthetic fixture, or a visible catalogue entry is not production approval. The engine remains unapproved until the full set of gates is evidenced.
