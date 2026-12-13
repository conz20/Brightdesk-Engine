# Local media processing

> **Status:** Proposed native capability boundary. No new Rust crate or exported N-API function is introduced by this document alone.

## Purpose

Brightdesk Engine may provide shared native operations for products that handle local images and other user-selected files. The Engine is the place for CPU-intensive, format-sensitive work when a native implementation is justified; product interfaces and product data models remain outside it.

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