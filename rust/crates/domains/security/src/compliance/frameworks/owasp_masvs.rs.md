# owasp_masvs.rs design contract

**Contract:** TRUST10-058 · **Owner lane:** Security · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/src/compliance/frameworks/owasp_masvs.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Separate platform, configuration and digest in mobile verification evidence.

## Boundary and compatibility

Security verifies protective inputs and decisions. It does not own downstream effect state. This proposal cannot replace the unresolved local governing Security contract. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

MobileEvidenceArtifactMismatch prevents transitive qualification between builds. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST10-058-A1

Android evidence cannot attest similar-named iOS build. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


---

## Candidate 102: source-anchored implementation readiness

# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/domains/security/src/compliance/frameworks/owasp_masvs.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/src/compliance/frameworks/owasp_masvs.rs). Start at the pinned review anchor **fn admits**, line 5; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/crates/domains/security/src/compliance/frameworks/owasp_masvs.rs:5` (`pub(super) fn admits(reference: &str, surface: Surface) -> bool {`): Mobile assurance framework includes a separate reference admission operation for reviewed categories.

Keep actor, Book, tenant and effect binding exact; current read permission is separate from historical commit. File-specific preservation: Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

Reconciliation rule: Mobile assurance reference and supplied mobile assessment result remain separate records, including separate artifact build identity when available.

# Integration

```text
scope and policy evidence
   ↓
rust/crates/domains/security/src/compliance/frameworks/owasp_masvs.rs
   ↓
protected caller, owner, or authorized reader
```

# Scalability

No semantic limit is imposed on the number of scoped policy records or eligible Books by this design. Existing limits remain visible compatibility behavior; meter scope or secret material explicitly and report a capacity or incomplete outcome.

# Determinism

Use stable identities and explicit ordering/versions; prohibit nondeterministic order from changing persisted meaning or amounts.

# Resource safety

Bound bounded execution and cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

# Errors

Deny or hold stale, unavailable or ambiguous authority; report an authorized reason without leaking other scopes.

# Serialization

Persist only required policy/actor references; do not encode raw credentials or infer scope from labels.

# Testing

File-specific proposed acceptance (NotRun): Synthetic mobile review M cites reference R but build assessment absent; mark reference recorded and build verification unavailable.

Exercise current permit, stale or revoked scope, and a denial with no unauthorized output. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F1155 · rust/crates/domains/security/src/compliance/frameworks/owasp_masvs.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/src/compliance/frameworks/owasp_masvs.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/src/compliance/frameworks/owasp_masvs.rs.md)

Source Git blob: 38228d449c330a3439df0ecd2e982c85855791eb. Companion SHA-256: df566a492bc07033a4748790749990e33c36b489e4b1c31d1ac8172134085e92.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/Cargo.toml): vimbai_service_security. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [fn admits, L5](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/src/compliance/frameworks/owasp_masvs.rs#L5)

### Implementation boundary

**Preserve:** Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

**Scope and protection:** Prove distinct ownership and current membership on independent and associated Books. One profile label must not change either permission or protected acceptance.

**Evidence required:** Check the qualified same-scope path, missing/expired authority refusal and forbidden cross-scope disclosure. Keep decision, execution and recorded evidence separate. No new fallback from absence.

[Shared Books contract](../../../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
