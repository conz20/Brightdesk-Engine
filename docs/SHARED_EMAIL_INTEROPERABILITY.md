# Brightdesk shared email interoperability

**Status:** Proposed architecture decision  
**Date:** 8 December 2026  
**Owner decision:** The requested customer email capability is a narrowly scoped exception to the existing customer-network restriction. It does not authorise general internet access, cloud sync, telemetry or background services.

## Decision summary

Brightdesk will provide one shared, provider-neutral email sending capability for the ten customer applications. Each product will call the same versioned Brightdesk interface; products will not implement separate SMTP clients or provider-specific authentication.

Brightdesk Pages will use this capability for Mail Merge. The other products may use it for appropriate, user-requested email actions such as sending a report, sharing an export, sending a form notification or sending a reminder. Product-specific workflows remain owned by each product.

This is an email-sending integration, not a Brightdesk mailbox, hosted email service, inbox, calendar, contacts service or eleventh product.

## Scope

The ten consumers are Pages, Sheets, Decks, Notes, Database, Forms, Lists, Planner, To Do and Workspace.

The shared capability must support:

- Any valid recipient address accepted by the selected sending provider, including recipients hosted by Gmail, Outlook, iCloud, Yahoo, business domains and other email services.
- Multiple sender-provider adapters behind one stable interface.
- Personalised messages and one-recipient-per-message Mail Merge delivery.
- Plain text and HTML bodies, safe attachments selected by the user, and delivery result reporting.
- Provider-specific limits, temporary failures, rejected recipients and authentication expiry.
- Local drafts and offline composition; sending is unavailable while offline.

“Works with any email address” means recipient addresses are not restricted to a Brightdesk or Microsoft domain. It does not mean every sender provider guarantees third-party access or unlimited sending. Provider policies, account settings, verification and rate limits still apply.

## Provider interoperability

Use standards and documented provider interfaces rather than copying another email application's implementation or branding.

1. **Standards-based SMTP submission** is the generic sending transport where the provider supports it.
2. **OAuth 2.0** is the preferred account authorisation method. Use the provider's supported SMTP SASL mechanism, such as XOAUTH2, or a documented provider API where SMTP is unavailable or unsuitable.
3. **Provider adapters** translate provider-specific OAuth flows, scopes, endpoints, limits and error responses into the shared Brightdesk contract.
4. **Generic custom SMTP** may be configured by the user with the provider's documented host, port, TLS mode and supported authentication. Never guess server settings.
5. Password-only SMTP authentication must not be assumed or required. App passwords may be offered only where a provider explicitly supports them and the user chooses that method; OAuth remains preferred.

Initial provider qualification targets are Gmail/Google accounts, Outlook.com and Microsoft-hosted mail, Apple iCloud Mail, Yahoo Mail and generic standards-compatible SMTP providers. A provider is not marked supported until its current official requirements, OAuth registration, sending path and automated/manual acceptance tests are verified.

## Authentication and credential handling

- The user chooses the sender account and completes authorisation with that email provider.
- Brightdesk does not create a Brightdesk account, username, password, mailbox or cloud identity.
- Use minimum necessary OAuth scopes. Default to send-only permission; do not request inbox-reading access for Mail Merge.
- Store refresh tokens only in the operating system's secure credential store. Never put access tokens, refresh tokens, passwords or client secrets in product settings files, logs, documents, backups or Git.
- Revoke and disconnect must remove the locally stored provider credential and stop future sends.
- Provider OAuth client registration, consent-screen verification and secret handling must be completed for each provider before claiming production support. No fake or shared public client secret may be embedded in the desktop application.

## Shared architecture and ownership

- **Brightdesk-Engine:** owns the shared native email transport boundary, provider-neutral message model, validation, secure dispatch and provider adapter interfaces, subject to cross-platform qualification.
- **Brightdesk-Common-Libs:** may own language-native data contracts and pure validation helpers only. It must not become a network client or own provider credentials.
- **Each product:** owns its email UI, message templates, local data selection, user consent, recipient preview and product-specific workflow.
- **Brightdesk Pages:** owns Mail Merge fields, recipient preview, per-record personalisation, document-to-email conversion and the send confirmation experience.
- **Brightdesk Suite:** may expose shared account connection settings, but does not become a mail server or replace product-level confirmation.
- **Brightdesk-AI:** is not required at runtime and must not receive recipient lists, message bodies, attachments or provider credentials.

No dependency on Brightdesk-Services, a Brightdesk-hosted relay, a paid email API, a package registry or a third-party cloud job service is permitted.

## Product behaviour and safety

Every send must be initiated by a clear user action. Before dispatch, show the sender, recipient count, recipient list or an accessible review, subject, message preview, attachments and any provider-imposed limit. Require explicit confirmation.

For Mail Merge:

- Generate a separate message for each recipient by default; never expose the recipient list to other recipients through To or Cc.
- Validate and preview merge fields before sending. Missing or invalid fields must be visible and must not silently become misleading content.
- Provide a test-send mode to an address selected by the user.
- Show per-recipient success, failure and retryable status without claiming delivery to the recipient's inbox when the provider only confirms acceptance.
- Do not automatically retry a message where the delivery outcome is ambiguous; prevent accidental duplicates.
- Respect provider rate limits and stop safely when a provider returns throttling or authentication errors.
- For bulk or marketing use, provide consent/suppression handling and an unsubscribe workflow where legally required; do not represent a send as compliant merely because the provider accepted it.

No hidden BCC campaigns, tracking pixels, open/read receipts, link tracking, telemetry, contact harvesting or unsolicited background sends.

## Network and privacy boundary

This capability is the only proposed new customer-facing external network exception in this decision:

- User-initiated OAuth with the selected email provider.
- User-initiated email submission to that provider.
- Provider responses necessary to complete the send and report its status.

It does not authorise general browsing, cloud sync, remote document storage, analytics, crash reporting, ads, external AI, remote templates, background mailbox polling or customer-data uploads to Brightdesk.

Documents, recipient sources, merge data and drafts remain local unless the user explicitly sends the resulting message and selected attachments through their chosen provider. Email sending cannot work offline; all other product functions must continue to work offline.

## Intellectual property and provider neutrality

Brightdesk will use its own names, UI, icons, wording and implementation. Gmail, Outlook, iCloud and Yahoo are compatibility targets only. Their names may be used descriptively to identify supported providers, subject to trademark rules. Do not copy their interfaces, logos, proprietary code or product-specific wording.

Use public standards and each provider's official developer documentation. Keep provider-specific behavior behind adapters so no provider defines the customer-facing Brightdesk experience.

## Delivery sequence and acceptance gates

1. Confirm the shared interface and security threat model.
2. Build provider-neutral message validation and dispatch contracts with tests before implementation.
3. Implement the generic SMTP submission adapter and secure credential-store boundary.
4. Qualify Gmail and Microsoft-hosted sender accounts using their official OAuth paths; then qualify iCloud, Yahoo and generic SMTP providers.
5. Implement Pages Mail Merge against the shared interface, including preview, one-recipient messages, test send, rate-limit handling and per-recipient results.
6. Add appropriate email actions to the other nine products one product at a time; do not force Mail Merge into products where it does not make sense.
7. Run GitHub-hosted CI on supported operating systems, provider sandbox/manual tests and security review before any production-support claim.

No production provider support may be claimed until OAuth app registration/verification, secure token storage, cross-platform tests, provider acceptance tests and user-facing disconnect/revoke behavior are complete. No automated merge or release is authorised by this document.

## Open questions

- Which provider OAuth registrations and consent verification steps can be completed for Brightdesk's public desktop application?
- Which operating-system credential-store APIs and cross-platform Rust crates meet the security and maintenance requirements?
- Which initial provider test accounts and sandbox arrangements are available without using paid services?
- What exact product-specific email actions should be enabled in each of the ten applications?

## References

- Google documents OAuth 2.0 authentication for IMAP, POP and SMTP, including SASL XOAUTH2: https://developers.google.com/workspace/gmail/imap/xoauth2-protocol
- Google documents third-party email client support and the move away from password-only access: https://knowledge.workspace.google.com/admin/sync/set-up-gmail-with-a-third-party-email-client
- Microsoft documents OAuth authentication for IMAP, POP and SMTP: https://learn.microsoft.com/exchange/client-developer/legacy-protocols/how-to-authenticate-an-imap-pop-smtp-application-by-using-oauth

## Runtime-location decision record — 8 December 2026

The detailed option comparison and proposed owner decision are recorded in [ADR-001: Shared Brightdesk Email runtime location](ADR-001-SHARED-EMAIL-RUNTIME.md).

**Proposed choice:** keep the canonical provider implementation in a separately isolated Node.js ESM package inside the existing private Brightdesk-Engine repository. The new package is not part of the existing Rust language/resource crates and has no direct Electron import. Each product vendors the exact reviewed runtime source and calls it through a thin, trusted main-process host adapter. Common-Libs remains provider-neutral schemas and pure validation; Design-System remains accessible compose/preview presentation only.

This proposal deliberately does **not** claim that the runtime exists. The credential-vault, OAuth, attachment, provider-network, packaged-platform and cross-product account-sharing gates in ADR-001 must be accepted and then implemented/tested before any sender provider is advertised as supported. No secrets, OAuth registration, runtime dependency, general network permission, merge or release is included.
