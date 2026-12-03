# idp.rs — implementation contract

Status: D2 candidate; target D4. Unclaimed local draft.

Source: `rust/crates/platform/identity/src/idp.rs` at `0801fdb6807c99f985a6a8ace878cf9de42345c6`, blob `d8f3d45381c30b8c11c9853e6fa5644286cc6ff9`. Full source inspected. Authority: root design, identity and zero-trust contracts, coverage readiness gates. Safe Rust 2021; no arbitrary business ceilings.

## Ownership and interface
Own provider configuration and lifecycle, not authentication or role grants. Replace concatenated registry key with structured `(OrganizationId, ProviderAlias)` within deployment scope. Proposed `ProviderRegistration`, `ProviderRevision(u64)`, `ProviderState { Draft, Validated, Active, Disabled, Retired }`, and `ProviderSnapshot` with private fields. `register(expected_revision, candidate, admin_evidence)`, `activate(expected_revision, validation_evidence)`, `disable(expected_revision, reason)`, `snapshot(scope, alias)` return typed results. Canonical IDs, evidence and persistence interfaces pending store audit.
## Lifecycle and algorithms
Draft -> Validated -> Active -> Disabled -> Retired; disabled may return to validated after fresh evidence. Every mutation checks scoped admin permission and expected revision, validates full configuration, commits audit and state atomically. Concurrent update loses with conflict, never overwrites. Rotation stages new keys, validates algorithm/key use, publishes a new immutable revision, and expires old keys according to explicit overlap and revocation rules. Emergency revocation takes precedence over overlap. Authentication binds provider revision and rechecks active state at session issuance. No mutable public reference may bypass validation.
Single issuer and audience authority: derive ClaimsPolicy from registration; reject conflicting duplicated fields. Explicit email verification policy, nonce policy and role mapping; no vendor name grants trust. Provider kind extensible through registered protocol adapters, unknown kinds disabled. Jurisdiction and locale come from explicit local configuration, not inferred from provider brand or IP. No universal country default. Secrets held by opaque references, never in Debug or public advertised output.
## Integration, resilience and migration
Reuse existing IdpRegistry as compatibility read view; migrate legacy keys from actual stored organisation and alias fields, quarantine collisions or conflicting policy fields. Existing enabled records require validation before activation. Persist revision and revocation state locally; independent organisations must not share mutable registry state. Offline configuration imports require local authorization and integrity evidence. Paginated admin listing with stable ordering; bounded per-tenant work. Failure of a provider must not disable unrelated local authentication. Do not bypass MFA or authorization for recovery.
## Acceptance tests
- Distinct tuple keys containing delimiters cannot collide.
- Unauthorized and cross-organisation mutations fail without state changes.
- Concurrent updates with same revision yield exactly one commit.
- Conflicting issuer/audience configuration rejected.
- Disabled or revoked provider cannot issue a new session, including racing verification.
- Key rotation retains only explicitly authorized overlap; emergency revoke denies immediately within local authority.
- No implicit jurisdiction or verified-email assumption.
- Advertised output and diagnostics contain no secrets.
- Crash between state and audit cannot expose partial activation.

## D4 gate
Resolve nested instructions, exact shared types, storage transactions, all consumers and dependency approval; reconcile tests and migration before declaring D4. No runtime tests executed.
