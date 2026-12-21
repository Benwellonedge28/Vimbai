# export_requirements.rs design contract

**Batch 076 implementation handoff reconciliation.** Retain existing evidence checks; a minimized projected export still needs current scoped permission and cannot substitute for full Book export evidence. See [operation contracts](../../../../../../review/BATCH-076-OPERATION-INDEX.md) and [acceptance method](../../../../../../review/BATCH-076-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Contract:** TRUST10-038 · **Owner lane:** Security · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/src/book_security/export_requirements.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Bind export to exact Book scope, recipient, revision, payload policy and current disclosure before release.

## Boundary and compatibility

Security verifies protective inputs and decisions. It does not own downstream effect state. This proposal cannot replace the unresolved local governing Security contract. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

BookExportProofStale leaves archive private. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST10-038-A1

Revoke after staging; no external archive release. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 112 readiness rider: Checkpoint candidate requires complete journal walk

[Review scope](../../../../../../review/BATCH-112-IMPORT-CAPTURE-EXPORT-PACKET.md). Existing design and scoped repository observations reconciled in this import, capture and export packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `772fa7c023b94967025648506097fd6be827725e`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Book Security and ledger verifier

**Typed input and preconditions:** BookScope, completed validation report, captured entries, observed head and exact evidence revision; pinned requires complete valid walk..

**Required result:** Export minimal scoped checkpoint candidate; distinguish trusted operator pin, actual archive and activation later.

**Failure/no-effect boundary:** Valid observed partial walk or expected count alone cannot produce checkpoint candidate.

**Acceptance cases (NotRun):**

- B112-05-A: Complete valid synthetic walk produces minimal prefix candidate tied to Book.
- B112-05-B: Hex-looking head and incomplete covered count yields no checkpoint candidate.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/crates/domains/security/src/book_security/export_requirements.rs:14](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/security/src/book_security/export_requirements.rs#L14).

Observed source: The pinned entry point names a candidate checkpoint, distinct from independently accepted/exported evidence.

Required boundary: A checkpoint export summary preserves candidate identity, reported verification status and independently confirmed delivery reference separately; a candidate label does not prove publication.

**File-specific proposed acceptance (NotRun):** An inert candidate summary has candidate edition C1 and no verification or delivered outcome, leave both unknown. No export, storage mutation or source access.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/domains/security/src/book_security/export_requirements.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/src/book_security/export_requirements.rs). Start at the pinned review anchor **fn checkpoint_candidate**, line 14; an anchor is not a verified runtime effect.

## Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

## Invariants

Keep actor, Book, tenant and effect binding exact; current read permission is separate from historical commit. File-specific preservation: Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

## Integration

```text
scope and policy evidence
   ↓
rust/crates/domains/security/src/book_security/export_requirements.rs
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

## F1114 · rust/crates/domains/security/src/book_security/export_requirements.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/src/book_security/export_requirements.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/src/book_security/export_requirements.rs.md)

Source Git blob: 772fa7c023b94967025648506097fd6be827725e. Companion SHA-256: 814d359bf5cd4fcf51fec66e4951f9376b0a076eac848269b093e9dc85e3de09.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/Cargo.toml): vimbai_service_security. Review type: source module. Static source verified; runtime NotRun.

#### Review anchors

- [fn checkpoint_candidate, L14](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/security/src/book_security/export_requirements.rs#L14)

#### Implementation boundary

**Preserve:** Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

**Scope and protection:** Prove distinct ownership and current membership on independent and associated Books. One profile label must not change either permission or protected acceptance.

**Evidence required:** Check the qualified same-scope path, missing/expired authority refusal and forbidden cross-scope disclosure. Keep decision, execution and recorded evidence separate. No new fallback from absence.

[Shared Books contract](../../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
