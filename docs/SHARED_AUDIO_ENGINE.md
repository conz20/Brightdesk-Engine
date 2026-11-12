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

## Product integration plan

Audio is a shared capability, not a mandatory feature in every product.

1. **Brightdesk Decks — first consumer.** The appropriate first workflow is local slide narration: record a speaker, review/play the recording, and use it with the presentation. Voice conversion can be an optional processing step only after a suitable local model has passed the gates below.
2. **Brightdesk Notes — second consumer.** Local voice memos and playback are a natural fit once the shared capture, storage and permission lifecycle is proven.
3. **Brightdesk Pages — separate accessibility work.** Read-aloud and dictation are speech features, not voice conversion. They need their own offline speech-engine and accessibility evaluation.
4. **Other products.** Do not add microphone controls to Sheets, Database, Forms, Lists, Planner, To Do or Workspace without a clearly defined product workflow.

No product UI has been changed by this foundation PR. Product integrations must be developed and tested in their own repositories.

## Voice-conversion model assessment

Reviewed 12 November 2026:

- **RVC** is the closest functional match to FakeYou Recast: audio-to-audio timbre conversion and real-time voice changing. Its code repository is MIT-licensed, but the reference model repository is extremely large (currently listed at 103 GB) and includes serialized model files flagged by the hosting platform as unsafe to load. The current project also relies on a Python 3.12 / PyTorch stack and hardware-specific dependency sets. A separate Rust real-time port is limited to Windows with NVIDIA CUDA and explicitly does not support macOS or Linux. This is useful architectural reference, not an approved Brightdesk dependency.
- **Seed-VC** provides zero-shot voice conversion but its source and published model use GPL-3.0, and the upstream project is archived. It is not selected for Brightdesk.
- **OpenVoice V2** is MIT-licensed and supports multilingual voice cloning, but its main workflow is text-to-speech voice cloning rather than the speech-to-speech conversion performed by FakeYou Recast. It is not a drop-in replacement.

References:
- [RVC source and licence](https://github.com/RVC-Project/Retrieval-based-Voice-Conversion-WebUI)
- [RVC model assets](https://huggingface.co/lj1995/VoiceConversionWebUI)
- [RVC Rust real-time port and platform limitations](https://github.com/Ramo-Inc/rvc-realtime)
- [Seed-VC source](https://github.com/Plachtaa/seed-vc) and [published model](https://huggingface.co/Plachta/Seed-VC)
- [OpenVoice V2 source and licence](https://github.com/myshell-ai/OpenVoice)

A model may only be selected after Brightdesk has verified, separately for the code, each model weight, and all supporting assets:

- Commercial redistribution and modification rights, including training-data and voice-performer rights.
- Safe model loading. Do not load untrusted pickle-based checkpoints in the customer application.
- Offline operation without third-party accounts, model downloaders or external inference services.
- A practical packaged size and acceptable storage, RAM and CPU/GPU use.
- Verified macOS ARM64, Windows x64 and Linux x64 inference, with a CPU fallback.
- Repeatable audio-quality, intelligibility, latency and resource tests using approved fixtures.

Do not fetch model files from public model hubs at application runtime. A model must be part of an approved Brightdesk-controlled installer/resource package or be supplied locally by the user with explicit local-import validation.

## Repository boundary

Keep platform-neutral PCM types in Brightdesk-Engine. A separate Brightdesk-Audio repository is **not justified yet**: no voice model or inference stack has passed the licence, hardware and packaging gates. Revisit the split only when a qualified audio runtime has its own independently versioned dependencies and release lifecycle.

