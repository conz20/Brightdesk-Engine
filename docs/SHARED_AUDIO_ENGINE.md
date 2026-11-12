# Shared Audio Foundation

## Purpose

Brightdesk-Engine owns reusable, platform-neutral audio data contracts for the ten Brightdesk customer products. Product interfaces and product-specific workflows remain in their own repositories.

## Current implementation

The brightdesk-audio-core crate defines:

- Validated PCM formats from 8 kHz through 192 kHz.
- One to eight interleaved audio channels.
- Normalized f32 linear PCM samples in the inclusive range [-1.0, 1.0].
- Complete-frame validation, sample validation and duration calculation.
- Empty buffers for stream boundaries.

The crate has no third-party dependencies and uses the workspace unsafe-code denial.

## Deliberate boundaries

This foundation does not yet record from microphones, enumerate audio devices, play sound, encode/decode audio files, resample audio, transcribe speech, synthesize speech or convert voices. It does not contact external services or download models.

Those features require separate platform adapters, product requirements, privacy controls, accessibility design, dependency review and cross-platform tests. The foundation is not a customer-facing feature and is not approved for production use by itself.

## Assessment of FakeYou Recast

The referenced FakeYou Recast repository is a complete desktop voice-conversion application rather than a reusable Brightdesk audio library. Its published setup instructions require libtorch 1.13, CUDA tooling and separately downloaded model files. Its source tree does not contain a repository LICENSE file.

Brightdesk therefore does not copy its source, assets, models, branding, FakeYou authentication or Discord integration. Reuse of its source is blocked unless the copyright holder supplies clear redistribution and modification terms. Its general audio workflow can be used as a product-design reference only.

## Required controls for future audio features

Before microphone capture or playback is integrated into a product:

- Request OS microphone permission only when the user starts a recording feature.
- Show a clear recording state and provide an immediate stop and cancel action.
- Keep recordings and processing local by default.
- Never upload customer audio or transcripts to an external service.
- Do not record in the background or continue after the user stops the feature.
- Set explicit duration and memory limits for recordings and processing buffers.
- Preserve user control over saving, replacing and deleting audio.

Before any voice-conversion or speech model is selected, verify its source licence, model licence, training-data terms, redistribution rights, offline operation, supported hardware and cross-platform footprint. Do not bundle a model until those checks are complete.

## Verification

Run the repository checks:

~~~sh
cargo fmt --all -- --check
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
~~~

CI currently targets the private macOS ARM64 runner. Windows, macOS Intel and Linux verification remains required before any shared audio capability can be approved for release.
