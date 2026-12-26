# tests.rs design contract

**Contract:** TRUST7-135 · **Owner lane:** Platform Identity · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/identity/src/tests.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Use synthetic protected enrollment, expired and concurrent factor fixtures; check independent durable issuance oracle separately from approval evidence.

## Boundary and compatibility

Identity supplies scoped authentication, assurance or session evidence. Security and access authorities own protected permissions. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

IdentityTestCoverageIncomplete remains NotRun for uncovered runtime cases. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-135-A1

Concurrent replay fixture supports at most one verified session issuance. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/crates/platform/identity/src/tests.rs:385](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/identity/src/tests.rs#L385).

Observed source: Pinned test declaration names localized message and stable diagnostic-code boundary; static test presence is not execution evidence.

Required boundary: Proposed test report preserves stable generic code identifier independently from localized presentation and observed execution status. Never output credential/token fixture material; unrun test remains NotRun.

**File-specific proposed acceptance (NotRun):** A toy diagnostic fixture summary labels the same generic code in two presentation locales, with expected code unchanged and no actual run result. Mark expectations only and NotRun; no authentication or fixture secret.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/platform/identity/src/tests.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/tests.rs). Start at the pinned review anchor **const NOW**, line 17; an anchor is not a verified runtime effect.

## Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

## Invariants

Keep actor, Book, tenant and effect binding exact; current read permission is separate from historical commit. File-specific preservation: Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

## Integration

```text
scope and policy evidence
   ↓
rust/crates/platform/identity/src/tests.rs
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

## F1678 · rust/crates/platform/identity/src/tests.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/tests.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/tests.rs.md)

Source Git blob: 48092b26fbb4515e11fc7629dab9c4112bdd708f. Companion SHA-256: 9d2905a8d308eb75bc17c8cdd37e86a4cc83ed48674a3ef3478c7c998d094c12.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/Cargo.toml): vimbai_sso. Review type: source module. Static source verified; runtime NotRun.

#### Review anchors

- [const NOW, L17](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/tests.rs#L17)
- [fn rsa_jwks, L19](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/tests.rs#L19)
- [fn ec_jwks, L23](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/tests.rs#L23)

Local test declarations located: 27; not executed by this card.

#### Implementation boundary

**Preserve:** Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

**Scope and protection:** Prove distinct ownership and current membership on independent and associated Books. One profile label must not change either permission or protected acceptance.

**Evidence required:** Check the qualified same-scope path, missing/expired authority refusal and forbidden cross-scope disclosure. Keep decision, execution and recorded evidence separate. No new fallback from absence.

[Shared Books contract](../../books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.

---

## Reconciled contract: Identity integration conformance

> Merged unchanged from the former design overlay. The source it describes has not changed since. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.

## Identity integration conformance
Source: rust/crates/platform/identity/src/tests.rs; blob 48092b26fbb4515e11fc7629dab9c4112bdd708f. Inspected first 18,000 of 23,944 characters; remaining portion pending.

Status: D2 candidate; target D4. Local unclaimed design draft. Source commit 0801fdb6807c99f985a6a8ace878cf9de42345c6. Authority: identity crate DESIGN.md and integration-audit.md; production behavior is owned by the corresponding implementation contracts, not fixtures. Safe Rust first-party tests. No tests executed in this batch.
### Ownership
Tests orchestrate claims, discovery, JOSE, SAML, locale, registry, sessions and SsoStore. Existing helpers rsa_jwks, ec_jwks, hmac_jwk, policy, rsa_provider, saml_provider and jwt_request provide deterministic setup. Preserve positive external vectors and stable public codes where safe. Do not preserve insecure direct session access or caller-selected nonce as authority.
### Proposed harness
Test cases contain case ID, fixture ID, policy revision, trusted clock, entropy schedule, initial state, operation, expected result and expected durable state delta. Inject deterministic clock and entropy only through test implementations of production interfaces. Use production transaction adapter contract with both memory and durable backends; memory success is not durable proof. Synchronize competing operations at the read/commit boundary, inject failure before commit and after commit before response, restart and inspect persisted state. No real credentials or network. Resource budgets are explicit test inputs, not universal limits. Fail closed on missing evidence.
### Acceptance matrix
1. RS256 and ES256 independent vectors verify under registered policies.
2. HS256 is accepted only under explicit symmetric trust policy.
3. Tampered, unsigned, unknown-key and ambiguous-key tokens fail.
4. Issuer, audience, purpose and nonce mismatch fail independently.
5. Expiration equality rejects; checked arithmetic handles extreme clocks.
6. Discovery rejects invalid URL structure and unapproved destinations.
7. SAML rejects unsigned consumed nodes and replay; detached legacy is separately classified.
8. Locale fallback honors supported preferences and never changes machine codes.
9. Disabled provider cannot authenticate or validate existing sessions under fallback policy.
10. Concurrent rotation has at most one successful state transition.
11. Cross-organisation session lookup, eviction and revocation cannot affect another scope.
12. Restart preserves revocation and audit evidence; failed commit issues no usable token.
13. Budget exhaustion denies without corrupting another tenant's state.
14. MFA challenge cannot authorize ordinary resource access.
### Freeze blockers
Read remaining tests, resolve nested instructions, inspect runtime consumers and actual transaction adapters, execute conformance on supported backends. No D4 claim.
