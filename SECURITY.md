# Brightdesk Security Policy

**Repository:** Brightdesk-Engine  
**Owner model:** Owner-controlled; repository access requires explicit approval for this repository and task.

## Supported versions

The Brightdesk 0.1.0 release is in preparation. Security fixes are assessed against the default `main` branch and the exact affected commit. Native engine releases must record their source revision, toolchain, build configuration and verification evidence.

## Reporting a vulnerability

Do not publish vulnerability details, exploit steps, credentials, private data or unreleased security information in public issues, pull requests, discussions or commits.

- **Public repositories:** Use GitHub's **Security → Report a vulnerability** option only when it is visible and enabled. A `SECURITY.md` file alone does not enable private vulnerability reporting.
- **If private reporting is unavailable:** Request a private reporting route without technical details, exploit code, secrets or sensitive material.
- **Private repositories:** Use an owner-approved private channel. Do not copy private source, binaries, crash dumps or build output to an unapproved external service.

No bug bounty or fixed response-time commitment is offered. Use synthetic examples and never attach personal information, tokens, signing keys or recovery codes.

## Scope and engineering safety

This policy covers native Rust and C/C++ code, Node-API bindings, memory and pointer boundaries, IPC, file access, parsers, data serialization, dependencies, build scripts and distributed native binaries.

Review unsafe code, FFI boundaries, file-system paths, encoding, input sizes, race conditions and error handling. Treat third-party native libraries as part of the software supply chain and track their exact versions and licences.

Customer-facing Brightdesk products remain local-first and offline-capable. Engine changes must not introduce telemetry, advertising, cloud synchronisation, remote AI processing or customer-content uploads.

## Response and handling

- Treat reports as confidential and share details only with people explicitly approved by the project owner.
- Preserve the minimum non-sensitive evidence needed to reproduce the issue.
- Revoke or rotate exposed credentials; removing them from a later commit is not sufficient.
- Record the affected API boundary, platform, toolchain, fix commit and verification.
- Coordinate public disclosure only after the issue and fix have been assessed.

## Repository access

A report, issue, pull request, fork or contribution does not grant repository access. CODEOWNERS requests review but does not enforce it unless a matching branch rule requires code-owner approval.

## Release security

Native binaries must be traceable to a reviewed source commit and locked dependency set. Keep signing keys outside Git. A checksum is not a digital signature; do not claim signed-release verification until an actual signed artifact and customer verification path have been tested.
