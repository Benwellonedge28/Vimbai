# jose.rs design contract

**Contract:** TRUST6-120 · **Owner lane:** Platform Identity · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/identity/src/jose.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Keep bounded parsing distinct from authoritative signature and claim validation under approved trust profile; protect raw token material.

## Boundary and compatibility

Identity supplies scoped authentication, assurance or session evidence. Security and access authorities own protected permissions. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

IssuerProofUnqualified provides no authenticated claims. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-120-A1

Required authority misbinding refuses synthetic test while valid control qualifies; no logs contain raw claims. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/crates/platform/identity/src/jose.rs:24](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/identity/src/jose.rs#L24).

Observed source: Pinned source declares token-format algorithm identifier vocabulary independently of actual token verification.

Required boundary: Format-readiness report stores declared identifier and independently supplied qualification state only; algorithm label or token metadata cannot establish authenticity, authorization or session. No token content, secret material or cryptographic procedures.

**File-specific proposed acceptance (NotRun):** A fabricated format descriptor lists declared identifier and verification absent. Keep NotRun/unknown qualification and no token processing or authentication.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/platform/identity/src/jose.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/jose.rs). Start at the pinned review anchor **enum Alg**, line 24; an anchor is not a verified runtime effect.

## Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

## Invariants

Keep actor, Book, tenant and effect binding exact; current read permission is separate from historical commit. File-specific preservation: Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

## Integration

```text
scope and policy evidence
   ↓
rust/crates/platform/identity/src/jose.rs
   ↓
protected caller, owner, or authorized reader
```

## Scalability

No semantic limit is imposed on the number of scoped policy records or eligible Books by this design. Existing limits remain visible compatibility behavior; meter scope or secret material explicitly and report a capacity or incomplete outcome.

## Determinism

Use stable identities and explicit ordering/versions; prohibit nondeterministic order from changing persisted meaning or amounts.

## Resource safety

Bound bounded execution and cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

## Errors

Deny or hold stale, unavailable or ambiguous authority; report an authorized reason without leaking other scopes.

## Serialization

Persist only required policy/actor references; do not encode raw credentials or infer scope from labels.

## Testing

Exercise current permit, stale or revoked scope, and a denial with no unauthorized output. New or proposed checks are NotRun unless qualifying results are identified below.


---




---

## F1669 · rust/crates/platform/identity/src/jose.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/jose.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/jose.rs.md)

Source Git blob: ee2298f11fb25eb60bf649dc46dd7f342d2236ae. Companion SHA-256: 324f5c2e42ce8de54693e80c8657e976f79bcd76311d2454a5d9eeff661726d0.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/Cargo.toml): vimbai_sso. Review type: source module. Static source verified; runtime NotRun.

#### Review anchors

- [enum Alg, L24](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/jose.rs#L24)
- [fn name, L38](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/jose.rs#L38)
- [fn parse, L54](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/jose.rs#L54)

#### Implementation boundary

**Preserve:** Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

**Scope and protection:** Prove distinct ownership and current membership on independent and associated Books. One profile label must not change either permission or protected acceptance.

**Evidence required:** Check the qualified same-scope path, missing/expired authority refusal and forbidden cross-scope disclosure. Keep decision, execution and recorded evidence separate. No new fallback from absence.

[Shared Books contract](../../books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.

---

## Reconciled contract: jose.rs — implementation specification

> Merged unchanged from the former design overlay. The source it describes has not changed since. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.

## jose.rs — implementation specification

Source blob `ee2298f11fb25eb60bf649dc46dd7f342d2236ae`.

Pinned commit `0801fdb6807c99f985a6a8ace878cf9de42345c6`. Proposed D2 specification, target D4; not frozen. Inherits security, resilience, sovereignty and coverage mandates. Owned Rust code forbids unsafe. No central runtime dependency or financial posting authority. All budgets are trusted deployment policy, never request-controlled.

### Ownership and interface
Own compact JWS parsing, key eligibility and signature verification; not issuer claim mapping or HTTP discovery. Preserve existing Alg/AlgPolicy/Jwk/Jwks compatibility through adapters. Proposed `ParsedJwt` has private fields and is explicitly untrusted; `VerifiedJwt` is opaque, constructible only by successful verification, binds issuer configuration revision, key fingerprint and algorithm. `parse(token: &str, budget: &JoseBudget) -> Result<ParsedJwt, SsoError>`; `verify(parsed: ParsedJwt, keys: &TrustedKeySet, policy: &ValidatedAlgPolicy) -> Result<VerifiedJwt, SsoError>`. TrustedKeySet comes only from configured provider authority, not token headers. JoseBudget includes input bytes, JSON depth, key count, decoded key bytes and verification work; checked allocation, no partial acceptance. Shared error catalogue and key fingerprint type pending reconciliation.
### Verification algorithm
Require exactly three nonempty compact segments; strict URL_SAFE_NO_PAD decode, reject duplicate JSON members recursively, non-object header/payload, unsupported critical headers and unsupported detached/unencoded payload modes. Preserve original signing bytes. Require supported algorithm explicitly allowed by validated provider policy; reject none and algorithm confusion. Select eligible key by exact kid, key type, algorithm, signature use and key_ops verify; absent kid requires exactly one eligible key. Reject duplicate eligible kid rather than selecting first. Never resolve token-supplied jku/x5u or embedded keys. Validate RSA modulus/exponent against approved security and resource policy before big integer work; validate EC coordinates exactly 32 bytes for P-256 before conversion; reject invalid point/signature length. HMAC only for explicitly trusted first-party symmetric providers with adequate key entropy/length and matching algorithm metadata; never ingest symmetric secrets from public JWKS. Verify using vetted libraries, PSS salt length equal to hash length, constant-time MAC comparison. No fallback algorithm. Return opaque verified token only after success; redact Debug for all token/key material, do not serialize proof as a reusable authorization grant.
### Resilience and migration
Unknown key may trigger one policy-bounded refresh through configured discovery authority, coalesced per provider; retry only with validated snapshot. Offline verification uses nonexpired trusted key snapshot and local revocation policy; stale or unavailable required evidence denies. Keep previous valid snapshot on failed refresh, never silently extend expiry. Migrate callers of verify_token and verify_with_key to VerifiedJwt; remove public unverified mapping path after consumer audit. Reject malformed input without panic, isolate expensive verification per tenant. Existing supported algorithms remain available subject to validated policy; unsupported algorithms remain explicit errors.
### Acceptance tests
1. Valid existing RS/PS/ES and authorized HS fixtures verify.
2. None and RSA/HMAC confusion rejected.
3. Duplicate kid and ambiguous missing kid rejected.
4. Invalid EC coordinate lengths return error without panic.
5. Duplicate claims/header members and unknown critical headers rejected.
6. Untrusted key URL cannot cause network access.
7. Wrong use/key_ops/algorithm and weak key rejected.
8. Oversized input rejected before expensive allocation or crypto.
9. Debug output contains no token or symmetric key.
10. Unverified ParsedJwt cannot construct VerifiedJwt through public API (compile-fail test).
### D4 blockers
Inspect discovery.rs, idp.rs, store.rs, fixtures and all consumers; reconcile cryptographic provider policy, key lifecycle, exact error variants and dependency versions. Tests not executed.

---

## Reconciled contract: Relocated specification

> Merged unchanged from the former design overlay. It was written against commit `0801fdb6807c99f985a6a8ace878cf9de42345c6`, so check its statements about existing behaviour against the current code first. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.

## Relocated specification

Canonical authority: `rust/crates/platform/identity/src/jose.rs.md`. This compatibility pointer defines no requirements.
