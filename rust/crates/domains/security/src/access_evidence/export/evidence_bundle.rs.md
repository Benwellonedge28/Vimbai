# evidence_bundle.rs design contract

**Contract:** TRUST12-005 · **Owner lane:** Security · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/src/access_evidence/export/evidence_bundle.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Assemble exact historical approval and original receipt under scoped version, then verify and separately authorize.

## Boundary and compatibility

Security verifies protective inputs and decisions. It does not own downstream effect state. This proposal cannot replace the unresolved local governing Security contract. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

EvidenceBundleIncomplete without match. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST12-005-A1

Unrelated receipt in same Book cannot qualify assembled proof. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 112 readiness rider: Bound and scope exact archived evidence before export

[Review scope](../../../../../../../review/BATCH-112-IMPORT-CAPTURE-EXPORT-PACKET.md). Existing design and scoped repository observations reconciled in this import, capture and export packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `437c8241c3678414b5df4a563716b3de153d2ad1`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Security archive; host applies permission

**Typed input and preconditions:** BookScope, PolicyId, ArchiveId, active context, byte budget; pinned rejects oversized JSON and checks scoped archive/receipt..

**Required result:** Assemble immutable archived revision and original receipt only after host disclosure check; track intent separately from bytes.

**Failure/no-effect boundary:** No fallback to latest policy, re-signing, or trust guessed from parsed shape.

**Acceptance cases (NotRun):**

- B112-02-A: Exact eligible archive returns original archived receipt at same revision.
- B112-02-B: Missing receipt or over-budget input yields no bundle result.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/crates/domains/security/src/access_evidence/export/evidence_bundle.rs:20](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/security/src/access_evidence/export/evidence_bundle.rs#L20).

Observed source: The pinned source declares a bundle type for approval evidence. A representation does not itself prove completeness, current authority or external delivery.

Required boundary: A read-side summary retains original evidence identity, edition, coverage state and independently supplied verification/delivery evidence separately. Existence of a bundle cannot grant access.

**File-specific proposed acceptance (NotRun):** Two inert bundle descriptors have same display reference with different coverage labels; one is incomplete. Preserve separate statuses and withhold any delivery or approval assertion.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/domains/security/src/access_evidence/export/evidence_bundle.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/src/access_evidence/export/evidence_bundle.rs). Start at the pinned review anchor **struct ApprovalEvidenceBundle**, line 20; an anchor is not a verified runtime effect.

## Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

## Invariants

Keep actor, Book, tenant and effect binding exact; current read permission is separate from historical commit. File-specific preservation: Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

## Integration

```text
scope and policy evidence
   ↓
rust/crates/domains/security/src/access_evidence/export/evidence_bundle.rs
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

## F1077 · rust/crates/domains/security/src/access_evidence/export/evidence_bundle.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/src/access_evidence/export/evidence_bundle.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/src/access_evidence/export/evidence_bundle.rs.md)

Source Git blob: 437c8241c3678414b5df4a563716b3de153d2ad1. Companion SHA-256: b1fdad164702f74f86dfc580182c83790dd2fd67e296f7bb79011dcb349f66e3.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/Cargo.toml): vimbai_service_security. Review type: source module. Static source verified; runtime NotRun.

#### Review anchors

- [struct ApprovalEvidenceBundle, L20](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/src/access_evidence/export/evidence_bundle.rs#L20)
- [fn from_json, L25](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/src/access_evidence/export/evidence_bundle.rs#L25)
- [fn export_approval, L34](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/src/access_evidence/export/evidence_bundle.rs#L34)

#### Implementation boundary

**Preserve:** Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

**Scope and protection:** Prove distinct ownership and current membership on independent and associated Books. One profile label must not change either permission or protected acceptance.

**Evidence required:** Check the qualified same-scope path, missing/expired authority refusal and forbidden cross-scope disclosure. Keep decision, execution and recorded evidence separate. No new fallback from absence.

[Shared Books contract](../../../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
