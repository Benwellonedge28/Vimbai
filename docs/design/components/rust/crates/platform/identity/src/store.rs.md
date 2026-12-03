# Authentication orchestration and persistence contract
Source: `rust/crates/platform/identity/src/store.rs`, blob `2fec738e98efd2c7b29dc6409ee8a779a388fbd1`.

## Authority and integration
Local draft, D2 candidate; target D4. Source commit `0801fdb6807c99f985a6a8ace878cf9de42345c6`. Follow identity, zero-trust, threat modelling and coverage contracts. Safe Rust only for new first-party Rust code. Proposed names below are not existing APIs. Resolve shared types, nested instructions, consumers and storage adapters before D4. No central service required. No arbitrary business ceilings; validated operational budgets must fail closed, not silently truncate. Public errors use stable redacted codes; protected diagnostics contain correlation identifiers, never credentials. No financial posting authority belongs here.

## Ownership and interfaces
Own orchestration, not cryptographic primitives or physical database. Replace public mutable registry/sessions with private dependencies. Proposed `begin_login(scope, provider, flow, trusted_context) -> Result<LoginChallenge, AuthFault>`; `complete_login(challenge_id, credential, trusted_context) -> Result<AuthOutcome, AuthFault>`; `validate_session(scope, bearer, trusted_context) -> Result<VerifiedSession, AuthFault>`. TrustedContext constructed only by runtime from clock, entropy and validated transport evidence; request DTO cannot supply time, entropy, expected nonce or trusted address. Credential variants distinguish OIDC ID token, access token (separate profile), standard SAML and explicitly enabled legacy detached SAML. No interchangeable token purposes. AuthOutcome secret wrapper is non-clone where practical, non-Debug, serialized only at authenticated response boundary.

## Persistence port and invariants
Proposed AuthRepository transaction port exposes scoped provider snapshot, challenge lookup, compare-and-consume challenge, assertion replay reservation, principal mapping, session issuance and durable audit outbox. Implement adapters only after actual database interfaces inspected. Unique keys: (organisation, provider_id, challenge_id), (organisation, issuer, assertion_id), scoped principal mapping and token verifier. Store challenge digest, expected nonce/request ID, recipient, flow, expiry, revision and state Pending/Consumed/Expired. State transitions monotonic. Replay retention covers maximum accepted credential lifetime plus leeway. Provider revision and authorization epoch checked at commit. In-memory adapter restricted to tests or explicitly ephemeral local profile; restart invalidates all its sessions and challenges.

## Authentication algorithm
1. Authorize provider administration separately; login resolves exact scoped enabled provider snapshot. Generate challenge from trusted entropy and persist before returning. Bind redirect/recipient, flow, expected nonce or SAML request ID to server state.
2. Load challenge and validate expiry, scope, purpose and revision. Verify credential using JOSE/claims or SAML verified-evidence contract; no public unverified mapping. For SAML compare signed InResponseTo and recipient to stored challenge, not request string length. Reject unsupported XML signature profile. Map external principal through stable issuer/subject identity; roles only via explicit local mapping.
3. Apply MFA/assurance policy; no session until required factors satisfied. In transaction recheck challenge, provider revision, principal state and replay uniqueness; consume challenge, reserve replay, issue session and append audit outbox together. Commit before returning success. Concurrent attempts have one winner; storage failure returns no bearer. Failed attempts record redacted evidence separately under bounded abuse controls.
4. Session validation resolves session's own scope and provider, rejects mismatches and missing policy; never unwrap_or_default. Delegate session lifecycle to session contract. Revocation requires scoped authority; no global user-id-only method.

## Failure handling and integration
No network fetch inside commit transaction; discovery/key refresh occurs before verification under approved endpoint policy. Stale key snapshots obey explicit freshness and revocation policy. Offline login allowed only for locally verifiable credentials and available local authoritative state; no federation fallback on failure. Partition resource budgets and rate limiting by deployment/organisation/principal, with bounded anonymous admission. Health reports actual dependency readiness, not unconditional healthy; no cross-tenant counts to unprivileged callers. Version from build metadata. Wire adapters retain compatible success fields during migration but never expose secrets in logs or URL. Outbox delivery idempotent by event ID; retry with bounded backoff and durable checkpoint. Restore requires replay and revocation watermark reconciliation or invalidate affected challenges/sessions. No automatic financial transaction follows authentication.

## Acceptance criteria
- A01: caller-provided time/entropy/nonce cannot override trusted context.
- A02: wrong organisation/provider/challenge binding denies.
- A03: SAML signed response ID mismatch denies regardless of string length.
- A04: two concurrent completions consume one challenge exactly once.
- A05: repeated assertion ID rejected across challenges within validity.
- A06: provider disabled between verification and commit denies issuance.
- A07: missing MFA assurance produces no session.
- A08: injected persistence failure returns no bearer and no partial commit.
- A09: crash after commit preserves replay state and audit outbox.
- A10: invalid provider never falls back to default session policy.
- A11: tenant-specific storage outage does not disable unrelated independent deployments.
- A12: health and diagnostics reveal no credential or unauthorized tenant metadata.

## D4 blockers
Inspect accounts, MFA, recovery, crate exports, actual API/local-runtime consumers, database transaction capabilities and nested instructions. Reconcile canonical types and migration of all public signatures; add executable conformance fixtures before freeze. These contracts specify desired behavior, not verified runtime guarantees.
