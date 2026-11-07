# Brightdesk Engine

Shared native and performance foundations for the Brightdesk product family.

> **Status:** Bootstrap repository — implementation not yet present.

## Purpose

Brightdesk Engine is intended to hold reusable native capabilities that genuinely benefit multiple products. Rust remains a first-class implementation language. Node.js 24.22.2 and Node-API are supported integration targets where a native boundary is justified.

## Current status

The verified repository currently contains only this README. No Rust workspace, Cargo manifest, Node-API package, source modules, tests or published engine interface has been confirmed. The repository is therefore not yet an operational shared engine.

## Planned responsibilities

- Shared native primitives with clear ownership and versioned interfaces.
- Node-API bindings for selected performance-sensitive operations.
- Safe input validation, bounded resource use and explicit error mapping.
- Cross-platform build configuration for Windows, macOS and Linux.
- Compatibility tests for every language binding and consuming product.

## Boundaries

- Product-specific behaviour stays in its product repository.
- AI models, prompts, agents and orchestration stay in private Brightdesk-AI.
- Do not move or replace existing Rust code from product repositories until equivalence tests and migration reviews pass.
- Do not introduce a Rust dependency where a simple existing implementation is sufficient.

## Initial acceptance gate

1. Agree the first shared API and its owner.
2. Add Cargo workspace and Node.js package metadata without changing consumer behaviour.
3. Add Rust unit tests and Node-API contract tests.
4. Build and test on supported platforms using existing free infrastructure.
5. Integrate one consumer behind a tested adapter before adding more consumers.

## Development

Preserve existing language/toolchain choices in every consumer. Use Node.js 24.22.2 where the product already specifies it. Record exact Rust toolchain versions in the workspace once created.

No package, runtime feature or platform support should be described as available until source, tests and build evidence exist.