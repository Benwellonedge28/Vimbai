# fixtures.rs design contract

**Contract:** TRUST7-131 · **Owner lane:** Platform Identity · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/identity/src/fixtures.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Use deterministic synthetic provider and account fixtures separated from runtime registration.

## Boundary and compatibility

Identity supplies scoped authentication, assurance or session evidence. Security and access authorities own protected permissions. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

FixtureProfileUnqualified cannot count as production evidence. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-131-A1

Production build cannot activate test-only registered fixture through normal configuration. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/crates/platform/identity/src/fixtures.rs:6](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/identity/src/fixtures.rs#L6).

Observed source: Pinned source declares a deterministic test-only fixture time anchor. Test sample records are not live credentials or production identity evidence.

Required boundary: Fixture register retains fixture class, fixed test-only input edition and actual execution status; sample material must never be output in diagnostics or qualify real authentication.

**File-specific proposed acceptance (NotRun):** A fictional test report references isolated fixture time label and observed runtime result absent. Mark expected inputs only and NotRun; no test values, tokens, secrets or credential activity.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/platform/identity/src/fixtures.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/fixtures.rs). Start at the pinned review anchor **const NOW_MICROS**, line 6; an anchor is not a verified runtime effect.

## Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

## Invariants

Keep actor, Book, tenant and effect binding exact; current read permission is separate from historical commit. File-specific preservation: Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

## Integration

```text
scope and policy evidence
   ↓
rust/crates/platform/identity/src/fixtures.rs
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

## F1666 · rust/crates/platform/identity/src/fixtures.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/fixtures.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/fixtures.rs.md)

Source Git blob: e8760e88e57afaf25c1569a8b4335cb1f2c50c87. Companion SHA-256: 4fd1ba423dc0810088b2f179f1120a2faab4fe297b689c542793315610d87b82.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/Cargo.toml): vimbai_sso. Review type: source module. Static source verified; runtime NotRun.

#### Review anchors

- [const NOW_MICROS, L6](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/fixtures.rs#L6)
- [const RSA_JWK_JSON, L9](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/fixtures.rs#L9)
- [const EC_JWK_JSON, L12](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/fixtures.rs#L12)

#### Implementation boundary

**Preserve:** Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

**Scope and protection:** Prove distinct ownership and current membership on independent and associated Books. One profile label must not change either permission or protected acceptance.

**Evidence required:** Check the qualified same-scope path, missing/expired authority refusal and forbidden cross-scope disclosure. Keep decision, execution and recorded evidence separate. No new fallback from absence.

[Shared Books contract](../../books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.

---

## Reconciled contract: Cryptographic interoperability fixtures

> Merged unchanged from the former design overlay. The source it describes has not changed since. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.

## Cryptographic interoperability fixtures
Source: rust/crates/platform/identity/src/fixtures.rs; blob e8760e88e57afaf25c1569a8b4335cb1f2c50c87; fully inspected.

Status: D2 candidate; target D4. Local unclaimed design draft. Source commit 0801fdb6807c99f985a6a8ace878cf9de42345c6. Authority: identity crate DESIGN.md and integration-audit.md; production behavior is owned by the corresponding implementation contracts, not fixtures. Safe Rust first-party tests. No tests executed in this batch.
### Ownership and interfaces
Test-only module owns immutable external signature vectors, not runtime keys. Preserve NOW_MICROS, RSA_JWK_JSON, EC_JWK_JSON, RS256_JWT, ES256_JWT, HS256_JWT, HS256_TEST_SECRET, EXPIRED_JWT, WRONG_AUDIENCE_JWT, WRONG_ISSUER_JWT, SAML_ASSERTION_XML and SAML_SIGNATURE_B64. Consumers: tests.rs; production builds must not expose fixtures. Existing comments identify Python cryptography/OpenSSL but do not establish exact generator versions or reproducibility. Detached SAML vector is not XMLDSig evidence.
### Proposed fixture manifest
Each vector records id, protocol, algorithm, expected outcome, exact input digest, public-key digest, clock, policy revision, generator name/version and provenance. Use test-only synthetic identities and keys. Record missing historical provenance as unknown; never invent it. Generation is an explicit offline developer task, not a network-dependent build step. New vectors include independent XMLDSig signer output, duplicate key IDs, invalid signatures, algorithm mismatch, audience and issuer mismatch, temporal boundaries and replay identifiers. Negative vectors must isolate the intended failure; use independently signed malformed claims when testing claims rather than signature rejection.
### Acceptance
1. Existing bytes remain unchanged unless a reviewed migration records both digests.
2. Independent verification reproduces positive results at fixture clock.
3. Each negative vector fails at its declared verification stage.
4. Fixture secrets are synthetic and unavailable in production artifacts.
5. Detached signatures and XMLDSig vectors are classified separately.
6. Manifest digest mismatch blocks conformance.
7. Tests run without network or real credentials.
8. Generator provenance is documented or explicitly unknown.
### Freeze blockers
Generator evidence, standard SAML implementation selection, dependency and consumer verification, test execution.
