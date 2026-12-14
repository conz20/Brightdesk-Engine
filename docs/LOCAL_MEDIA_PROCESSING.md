# Local media processing

> **Status:** The first platform-neutral helper is implemented in `brightdesk-engine-core`: a MIME-to-canonical-extension map for common media and Office formats. Image decoding, signature inspection and resize operations remain proposals; this helper does not inspect bytes or validate content.

## Purpose

Brightdesk Engine may provide shared native operations for products that handle local images and other user-selected files. The Engine is the place for CPU-intensive, format-sensitive work when a native implementation is justified; product interfaces and product data models remain outside it.

## Implemented helper

`brightdesk_engine_core::media_file_type::FileExtension` maps a MIME value that has already been established by a trusted caller to a canonical file extension. It includes the media mappings adapted from ArtCraft's MIME extension enum and adds common Office/OpenDocument, PDF, CSV and text formats. It normalises ASCII case and ignores optional MIME parameters.

This helper is deliberately not a content sniffer. Do not infer trust from a filename or MIME value, and do not use this map as a security boundary. The caller must still inspect file signatures and use a bounded, format-aware decoder before accepting or processing a file.

## Candidate operations

1. Inspect file signatures and identify supported media types from bytes, not from filenames alone.
2. Read image metadata safely and reject unsupported formats, corrupt headers, excessive dimensions or pixel counts before full decode.
3. Resize images with an explicit fit policy: preserve the complete image within a maximum box, or fill and crop to a requested box.
4. Produce deterministic preview bytes with documented format, quality and dimension limits.
5. Return structured, bounded errors without exposing absolute paths or file content.

## Required safeguards

- Operate only on a local byte buffer or a path already resolved by a product-owned trusted file service.
- Never fetch remote URLs or follow a media descriptor as a network instruction.
- Enforce maximum input bytes, decoded pixels, output dimensions and processing concurrency.
- Avoid unbounded allocation and release temporary buffers promptly.
- Do not overwrite the source file; return a new preview or output buffer.
- Keep N-API exports stable, typed and covered by Rust and Node.js tests.
- Keep platform-specific code behind a portable interface and verify Windows, macOS and Linux.

## Integration boundary

The Engine does not own product file records, document schemas, attachments, slide content, spreadsheet cells, task status or user-facing progress. Products call the native operation through their existing trusted adapter and decide how to store, cache, display or export the result.

## Implementation gate

Before adding dependencies or exported functions, inspect the current workspace and lockfile, write failing tests for invalid signatures, corrupt data, over-limit dimensions and resize geometry, then implement and run the repository's complete Rust and Node test commands.

## Additional filesystem utility review (not imported)

The following source files were inspected from the tagged release:

- `crates/lib/files/filesys/src/rename_across_devices.rs` (blob `13c53b84ed08a76759ffc814a72969852d472328`): attempts a normal rename, then handles the cross-device error by copying to the destination and deleting the source. Its documentation explicitly says it overwrites an existing destination. The fallback does not provide the no-overwrite atomic install and read-back integrity contract required for Brightdesk resource replacement, so it is not imported.
- `crates/lib/files/filesys/src/file_size.rs` (blob `f657eb4ea147535b972bf28b5748ffe8665f4056`): calls `std::fs::metadata`, which follows a symlink. Its subsequent symlink test therefore cannot reliably distinguish the link from its target. Brightdesk uses `symlink_metadata` in its local-file helper instead.
- `crates/lib/files/filesys/src/file_deletion/safe_delete_files_and_directories.rs` (blob `75503bdba8066e5a3ec3283048a8cecc673c1ffc`): is deliberately infallible and logs errors while continuing through recursive deletion. That is not an appropriate contract for preserving the user's current files or recovery data.
- `crates/lib/files/filesys/src/recursively_find_file_by_name.rs` (blob `5b93eee0dfe7ef8a8c71e5f885bd62d67cb1aae4`) and `filename_concat.rs` (blob `40d7ca8966df772d7ec4ae48dba6dc838644e26e`) are narrow lookup/path-string helpers, not a safe archive extraction or path containment layer.

Brightdesk Engine's existing `crates/brightdesk-engine-core/src/local_files.rs` already checks with `symlink_metadata`, rejects symlinks for file sizing/reading, returns explicit I/O errors and bounds text reads. No replacement filesystem code was copied from these upstream modules.


## Implemented helper: aspect-fit dimension planning

The `media_dimensions` module exposes `fit_dimensions(source_width, source_height, max_width, max_height)`. It calculates integer output dimensions that fit the complete source image inside the requested bounds while preserving the aspect ratio as closely as integer pixels allow. It never upscales and rejects zero source dimensions or zero target bounds.

This is planning only. It does not inspect file signatures, decode source data, enforce decoded-pixel limits, resize pixels or write files. The caller must perform those operations through a bounded, format-aware local pipeline. The helper adds no image-decoding dependency.

The fit calculation is adapted from a permissively licensed upstream image-resize helper; attribution and the selected MIT licence are recorded in `THIRD_PARTY_NOTICES.md`.
