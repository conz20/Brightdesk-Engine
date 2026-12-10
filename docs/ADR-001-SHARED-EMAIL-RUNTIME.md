# ADR-001: Shared Brightdesk Email runtime location

- **Status:** Proposed — pending owner review
- **Date:** 8 December 2026
- **Decision owner:** Brightdesk
- **Related:** Engine issue [#20](https://github.com/conz20/Brightdesk-Engine/issues/20), Engine PR [#19](https://github.com/conz20/Brightdesk-Engine/pull/19), Pages issue [#241](https://github.com/conz20/Brightdesk-Pages/issues/241), Common-Libs issue [#16](https://github.com/conz20/Brightdesk-Common-Libs/issues/16), Design-System issue [#26](https://github.com/conz20/Brightdesk-Design-System/issues/26)

## Context

Brightdesk needs one secure, provider-neutral email-delivery capability for Pages, Sheets, Decks, Notes, Database, Forms, Lists, Planner, To Do and Workspace. Pages needs it for personalised email Mail Merge. Other products may use the same capability for context-appropriate user-requested sends.

This is an email integration, not an eleventh product, Brightdesk mailbox, mail server, relay, account system or Microsoft 365 integration. Recipients may use any valid address accepted by the sender provider. Sender-provider support is a separately qualified capability.

The existing repository boundaries are:

- **Brightdesk-Engine** is private shared native/runtime infrastructure. Its current Rust crates provide resource-path safety and language-processing foundations; it has no existing email transport. Any email work must be isolated from those crates.
- **Brightdesk-Common-Libs** owns small, provider-neutral schemas and pure validation. It must not own network clients, OAuth handlers, secrets, Electron APIs or file-system access.
- **Brightdesk-Design-System** owns shared UI presentation components. It must not authenticate with providers or send messages.
- **Each product** owns its user journey, content conversion, user confirmation and thin Electron main-process integration.
- **Brightdesk-Common-Actions** owns engineering workflows, not customer runtime code.

A separate runtime repository would add a new repository, backup/Project #4 inventory and cross-repository maintenance surface. Duplicating provider implementations in each product would create ten security-sensitive transports and allow their behaviour to drift.

## Decision

Use **Brightdesk-Engine as the canonical source repository for a separately isolated Node.js ESM package**, provisionally located at `packages/email-runtime/`.

The new package is a distinct runtime module; it is not a Rust crate, does not link against the spelling or resource-path engine, and must not change their current behaviour. It owns the shared provider adapters, provider-neutral delivery orchestration, provider error mapping, user-initiated OAuth/PKCE flow helpers and send/batch state machine.

The package has no direct Electron import and no renderer entry point. It receives narrow host capabilities from the product's trusted Electron main process through versioned interfaces:

1. **Credential vault adapter:** put/get/delete opaque credentials in the operating system's secure credential store. It must fail closed when the OS backend is unavailable or does not provide secure storage.
2. **User-interaction adapter:** open the provider authorisation page in the system browser, receive and validate the one-time callback, and surface connection/disconnection results.
3. **Attachment adapter:** resolve only user-selected opaque attachment IDs to open file handles/streams after main-process validation of path, symlink, type, size and changed-file identity.
4. **Transport adapter:** use bounded TLS-protected HTTPS or SMTP connections for the selected provider. No renderer network access is permitted.
5. **Clock/random adapter:** use cryptographically secure values for PKCE, state, nonce and request IDs; tests may inject deterministic sources.

Provider-specific code remains in this one canonical package. A product must not implement a second Gmail, Outlook or SMTP adapter. The host adapter is deliberately small and limited to Electron/platform duties.

### Distribution to the ten products

- Engine remains the source of truth for the runtime source and its tests.
- Each product vendors the reviewed runtime source from an exact Engine commit into its own packaged source tree, with a manifest recording repository, commit SHA, file paths and blob hashes.
- Consumers pin an explicit runtime API/version. Updating a vendor copy is a reviewed product PR; no runtime Git fetch, npm registry access, remote module loading or Git submodule network requirement is allowed after installation.
- Common-Libs contracts remain a separate versioned dependency. The runtime consumes those contract definitions and must not invent a competing schema.
- The ten products share the same provider implementation but retain product-specific content conversion, composer invocation and confirmation UI.

This keeps every installed product independently launchable and usable offline for ordinary document work. Email connection and send are explicit user-initiated network exceptions only.

## Alternatives considered

| Option | Advantages | Disadvantages | Decision |
|---|---|---|---|
| Put an isolated Node.js package in Brightdesk-Engine | Uses an existing private shared-runtime repository; one canonical provider implementation; no additional repository; aligns with the existing offline vendoring model; can keep the current Rust crates untouched | Engine gains a second implementation language and a customer-network capability; requires strict package isolation, separate threat review and updated repository boundaries | **Choose**, with the isolation and host-adapter rules above |
| Create a dedicated private Brightdesk-Email repository | Cleanest conceptual separation; independent ownership and release cadence | Adds another repository to inventory, backup and Project #4; creates more cross-repository permissions and workflow maintenance; still needs product vendoring and platform adapters | Reject for now; revisit only if the module grows beyond Engine's maintainable boundary |
| Implement the runtime in each product's Electron main process | Uses each product's existing trust boundary; no new shared runtime | Duplicates provider authentication, MIME/SMTP/API handling, rate limits, token lifecycle and security fixes across ten products; creates inconsistent support and test results | Reject; products receive only thin host adapters and vendor the same reviewed runtime |
| Put runtime/network code in Common-Libs or Design-System | Superficially reuses existing shared repositories | Violates their documented pure-contract and presentation-only responsibilities; would mix network credentials or UI with the wrong trust boundary | Reject |

## Security and privacy consequences

The runtime must preserve all of these boundaries:

- No Brightdesk user account, password, profile, subscription or mailbox.
- No Microsoft 365, OneDrive, SharePoint, Teams, Office Add-ins, Outlook desktop application or Microsoft Graph document-service dependency.
- Gmail and personal Outlook.com are the first sender-provider qualification targets. iCloud, Yahoo, AOL, Fastmail, Zoho, ISP and custom-domain senders remain candidates until separately tested. Do not label a provider supported from its name or a successful OAuth screen alone.
- Use OAuth 2.0 Authorization Code with PKCE and least-privilege send scopes wherever supported. Desktop client IDs are public configuration, never client secrets. Do not embed client secrets.
- Refresh/access tokens and app-specific credentials never enter the renderer, Common-Libs contracts, documents, exported settings, logs, diagnostic reports or Git.
- Use the OS credential vault. If a platform cannot provide secure storage, connection/send is unavailable with a clear explanation; do not fall back to plaintext files, localStorage, key-value JSON or a weak homemade cipher.
- Account sharing across products may use one Brightdesk Email credential-vault namespace only after packaged Windows, macOS and Linux tests prove that all ten products can access it safely under the user's OS account. Do not assume cross-app Keychain/DPAPI/Secret-Service access or weaken OS ACLs to make sharing work. If the safe shared-vault proof fails on an OS, keep the connection scoped to the product until an approved design solves it.
- Network access occurs only during a user-started Connect or Send action, including a token refresh necessary for that action. No inbox, contacts or calendar sync, polling, background sending, tracking pixels, read receipts, telemetry or silent retries.
- Show sender, recipients, subject, body and attachment names/sizes before every send. Require explicit confirmation for each single message and bounded batch.
- Mail Merge sends one separate message per recipient by default. Report each message as accepted, rejected, unknown or cancelled. Provider acceptance does not mean inbox delivery. Do not automatically retry an ambiguous submission.
- Provider TLS, endpoint validation, redirects, OAuth state/PKCE, token expiry, rate limits, MIME/header injection, HTML sanitisation, attachment size/type/path and symlink checks require explicit tests.
- Provider traffic goes directly from the user's product to the chosen email provider. Brightdesk does not host, relay, proxy, store or upload customer documents.

## Operational and testing consequences

- Add a separate Node package manifest and lockfile for the isolated module only if/when implementation needs dependencies. Keep Node.js at the approved Brightdesk baseline and pin all dependencies.
- Begin with no provider credentials or registration data in source control. Store non-secret public client configuration separately from user tokens.
- Tests use synthetic identities and fixtures only; never commit real addresses, credentials, message bodies or attachment bytes.
- GitHub-hosted Linux, Windows and macOS checks must test the pure runtime, provider protocol boundaries, host adapter contracts and package provenance. No paid runner, personal Mac, owner-operated service or live provider account is a routine test dependency.
- Live provider delivery is a separate owner-controlled acceptance stage using test accounts and explicit manual approval. It must not be simulated and then reported as real delivery.
- Each product needs renderer/main IPC sender validation, packaged credential-vault tests, attachment safety tests, UI keyboard/screen-reader checks and explicit user-confirmation tests before it can advertise sending.

## Delivery sequence

1. Review and accept this ADR and the threat boundaries.
2. Reconcile and approve one Common-Libs contract PR; close or supersede duplicate contract branches only after exact diff comparison.
3. Define and test the Engine runtime public API and provider adapter contracts with no network access.
4. Add secure credential-vault and user-selected attachment host interfaces; fail closed on unsupported backends.
5. Implement and test one provider adapter at a time, starting with Gmail and personal Outlook.com after official registration requirements are confirmed.
6. Vendor the exact tested runtime and contract into Pages first. Build Pages compose, preview, confirmation and individual-recipient Mail Merge.
7. Prove real provider delivery with owner-controlled test accounts, then port the same runtime and UI components to the other nine products.

No OAuth registration, provider secrets, network permissions, runtime dependency, merge or release is authorised by this ADR. Runtime implementation requires a separate approved, test-first pull request after this decision is reviewed.

## Open questions before runtime implementation

- Confirm the provider's currently documented OAuth scopes, supported send API/protocol, public-client registration and verification gates for Gmail and personal Outlook.com.
- Prove cross-product OS credential-vault access on Windows, macOS and Linux without weakening per-user security.
- Select and license any SMTP/MIME implementation dependency only after comparing maintenance, security history, Node/Electron compatibility and transitive licences.
- Confirm the minimum provider-neutral contract version and exact ten-product consumer fixtures.
- Decide whether the host uses Electron's secure storage API or a separately qualified OS credential-vault adapter; never assume a plaintext fallback is acceptable.

## References

- [Brightdesk shared email interoperability proposal](SHARED_EMAIL_INTEROPERABILITY.md)
- [Brightdesk Pages email and Mail Merge specification](https://github.com/conz20/Brightdesk-Pages/blob/main/docs/PAGES_EMAIL_INTEGRATION_AND_MAIL_MERGE_SPEC.md)
- [Brightdesk Common-Libs email contract issue](https://github.com/conz20/Brightdesk-Common-Libs/issues/16)
- [Brightdesk Design-System Email components issue](https://github.com/conz20/Brightdesk-Design-System/issues/26)
