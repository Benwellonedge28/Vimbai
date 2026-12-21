# verification.rs design contract

**Contract:** TRUST6-053 · **Owner lane:** Security · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/src/access_evidence/export/verification.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Verify signed proposal binding and each independently required approval constituent.

## Boundary and compatibility

Security verifies protective inputs and decisions. It does not own downstream effect state. This proposal cannot replace the unresolved local governing Security contract. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

EvidenceBundleIncomplete cannot prove quorum. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-053-A1

Remove one required approver and observe no qualified approval. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 112 readiness rider: Use external trust anchor and expected scope

[Review scope](../../../../../../../review/BATCH-112-IMPORT-CAPTURE-EXPORT-PACKET.md). Existing design and scoped repository observations reconciled in this import, capture and export packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `0d262255810fd610f6d45c9c06b75eef6b8d9ec0`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Receipt verifier

**Typed input and preconditions:** Expected archival scope, immutable policy digest, trusted independently obtained key and encoded original approval; pinned verifies signature, scope, revision and approval binding..

**Required result:** Produce VerifiedApproval tied to exact original archival revision; current authorization is a separately evaluated state.

**Failure/no-effect boundary:** Trusted signature alone not permission to displace active policy; no wider purpose allowed.

**Acceptance cases (NotRun):**

- B112-04-A: Same-scope authentic historical approval verifies and remains historical.
- B112-04-B: Authentic approval for different policy fails expected-scope check before summary use.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/crates/domains/security/src/access_evidence/export/verification.rs:14](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/security/src/access_evidence/export/verification.rs#L14).

Observed source: A separate verified-approval result type exists in the pinned source. Static declaration alone is not evidence that a particular approval verified.

Required boundary: Verification summary retains original approval reference and external verification result apart from proposal or export metadata; no authorization is issued by report presence.

**File-specific proposed acceptance (NotRun):** A fabricated approval descriptor has generic verification label but no qualifying outcome reference. Report unqualified/unknown, no operation or disclosure.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/domains/security/src/access_evidence/export/verification.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/src/access_evidence/export/verification.rs). Start at the pinned review anchor **struct VerifiedApproval**, line 14; an anchor is not a verified runtime effect.

## Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

## Invariants

Keep actor, Book, tenant and effect binding exact; current read permission is separate from historical commit. File-specific preservation: Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

## Integration

```text
scope and policy evidence
   ↓
rust/crates/domains/security/src/access_evidence/export/verification.rs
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

## F1079 · rust/crates/domains/security/src/access_evidence/export/verification.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/src/access_evidence/export/verification.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/src/access_evidence/export/verification.rs.md)

Source Git blob: 0d262255810fd610f6d45c9c06b75eef6b8d9ec0. Companion SHA-256: a300f3b9309d69e00c4786e3550c00890ac234c84318b6e1e3f93f19e2fd5d58.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/Cargo.toml): vimbai_service_security. Review type: source module. Static source verified; runtime NotRun.

#### Review anchors

- [struct VerifiedApproval, L14](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/src/access_evidence/export/verification.rs#L14)
- [fn verify_bundle, L19](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/src/access_evidence/export/verification.rs#L19)

#### Implementation boundary

**Preserve:** Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

**Scope and protection:** Prove distinct ownership and current membership on independent and associated Books. One profile label must not change either permission or protected acceptance.

**Evidence required:** Check the qualified same-scope path, missing/expired authority refusal and forbidden cross-scope disclosure. Keep decision, execution and recorded evidence separate. No new fallback from absence.

[Shared Books contract](../../../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
