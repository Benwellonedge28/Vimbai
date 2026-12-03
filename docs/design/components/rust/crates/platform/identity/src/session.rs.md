# Session lifecycle implementation contract
Source: `rust/crates/platform/identity/src/session.rs`, blob `70f9c11d6ffa02ad8438b25a28f34e837a110852`.

## Authority and integration
Local draft, D2 candidate; target D4. Source commit `0801fdb6807c99f985a6a8ace878cf9de42345c6`. Follow identity, zero-trust, threat modelling and coverage contracts. Safe Rust only for new first-party Rust code. Proposed names below are not existing APIs. Resolve shared types, nested instructions, consumers and storage adapters before D4. No central service required. No arbitrary business ceilings; validated operational budgets must fail closed, not silently truncate. Public errors use stable redacted codes; protected diagnostics contain correlation identifiers, never credentials. No financial posting authority belongs here.

## Ownership and data model
Own session lifecycle, expiry, rotation and revocation semantics; not provider registration, credential verification, RBAC, or physical persistence. Replace public bearer-bearing Session with a private record and redacted projection. Proposed SessionKey = (deployment, organisation, session_id); PrincipalKey = (organisation, issuer/provider stable ID, subject). SessionRecord holds principal, provider revision, authorization epoch, credential assurance, token verifier, generation, creation/last-use/absolute/idle timestamps, binding policy and state. Secret token returned only at issuance/rotation through a non-Debug wrapper. Persist keyed digest with key version, never raw bearer or rotated_from bearer. Use entropy provider from crypto contract; independent random token of at least 256 bits. Key rotation supports explicit verifier key versions until expiration or revocation.

## Interfaces and state machine
Proposed `open(verified: VerifiedIdentity, policy: ValidatedSessionPolicy, ctx: TrustedContext) -> Result<IssuedSession, SessionFault>`; `validate(scope: SessionScope, bearer: SecretToken, ctx: TrustedContext) -> Result<ValidatedSession, SessionFault>`; `revoke(scope, session_id, expected_revision, authority) -> Result<RevocationReceipt, SessionFault>`. Actual type paths pending integration. States Active -> Revoked/Expired/Evicted; terminal states never reactivate. Rotation advances generation within Active. A policy update or revocation epoch mismatch requires revalidation or reauthentication; never trust stale roles as authorization. Validate positive TTLs, idle <= absolute, checked additions; zero session cap means explicit Unlimited variant, not sentinel. Expiry is exclusive. Clock rollback beyond configured tolerance denies sensitive validation until trusted time recovered.

## Transaction algorithm
1. Resolve scoped provider and principal, verify current revision and revocation epoch. Missing/disabled provider denies.
2. Obtain trusted time, validate binding (missing required evidence denies), compare verifier and generation; check both expiry boundaries.
3. Under serializable transaction or equivalent CAS, recheck all security revisions. For issuance, prune expired sessions and enforce scoped cap using stable order (created_at, session_id). For rotation, generate fresh token, reserve unique verifier, update generation and idle deadline capped at absolute deadline; retire prior verifier in same commit. Collision or entropy failure aborts without eviction or partial rotation.
4. Commit state and durable audit outbox atomically before returning bearer. Concurrent rotation permits only one winner. Lost response requires reauthentication, not reuse of retired token. Prefer explicit refresh rotation rather than per-request rotation for concurrent clients; compatibility migration requires client audit.
5. Revoke by scoped ID or principal epoch; bulk revocation is logically immediate even if physical cleanup is paginated. Prune with cursor and budget, audit terminal transitions. Never silently drop audit evidence when memory is full.

## Isolation, recovery and migration
Partition storage and work quotas by organisation. Offline sessions are local to the issuing authority and policy expiry; no cross-node acceptance without explicit federation. Restoring an old snapshot must not resurrect revoked tokens: reconcile trusted revocation watermark or invalidate all restored sessions and require login. Migrate legacy in-memory sessions by reauthentication rather than persisting plaintext. Keep legacy response fields only in explicit wire adapter, remove token enumeration and URL token transport. Address binding uses trusted proxy context, not arbitrary headers; IP is supplementary evidence, not identity. Audit retention is deployment policy with protected export and legal holds; audit failure blocks security mutations.

## Acceptance criteria
- S01: same subject in two organisations cannot evict or revoke the other.
- S02: disabled or missing provider denies existing session validation.
- S03: missing required address denies; spoofed forwarded header cannot satisfy binding.
- S04: expiry equality denies; overflow and invalid TTL return typed errors.
- S05: concurrent rotation yields one winner; old token never validates again.
- S06: injected token collision leaves existing records intact.
- S07: entropy failure before commit leaves no eviction or session mutation.
- S08: crash before/after commit preserves state/outbox atomicity.
- S09: restored stale snapshot cannot revive revoked credentials.
- S10: logs, Debug, persistence and audit contain no raw bearer.
- S11: cap enforcement deterministic under concurrent issuance.
- S12: offline expiry and revocation watermark failure deny rather than extend trust.
