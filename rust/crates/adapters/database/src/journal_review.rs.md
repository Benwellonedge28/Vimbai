# journal_review.rs design contract

**Contract:** TRUST6-012 · **Owner lane:** Database adapter · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/journal_review.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Persist approved current review with exact submission hash and policy version, no draft promotion from preview.

## Boundary and compatibility

The adapter enforces approved scoped persistence and conditional barriers. It cannot mint authority, decide accounting policy, or author a financial effect independently. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

JournalReviewStale blocks changed payload. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-012-A1

Adjust submission after approval; no acceptance or scope broadening. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/crates/adapters/database/src/journal_review.rs:14](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/adapters/database/src/journal_review.rs#L14).

Observed source: The pinned module declares a named review-admission evidence field; presence of that field alone cannot verify current approval or a committed journal.

Required boundary: Review evidence projection preserves original journal edition and separate vote/admission-reference state; a recorded historical review does not prove approval of a changed edition. Preserve SR04 NotRun.

**File-specific proposed acceptance (NotRun):** Two inert review descriptors reference editions J1/J2 and only J1 has original vote-reference marker. J2 remains review-unqualified, no authorization or journal effects.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/adapters/database/src/journal_review.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/journal_review.rs). Start at the pinned review anchor **const VOTE_ADMISSION_FIELD**, line 14; an anchor is not a verified runtime effect.

## Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

## Invariants

Revision 44 source observation at 2187ba166dcc (blob c8fbfa72b7383ace785b849998d056bc006f5814): Module verifies durable approval votes.

Proposed protected behavior: Bind votes to canonical payload and actor/epoch; stale votes do not carry to changed journal.

Compare original key and digest at the owner. Unknown is not a rejection; no grant or writer activation on restore. File-specific preservation: Require exact transaction fence, owner readback and verified archive bytes before target activation.

Keep the review decision and its eligible one-time application distinct from a posted receipt. Scope review use to the immutable reviewed facts and consume it with the protected effect when required.

## Integration

```text
scoped command, original key and immutable request
   ↓
rust/crates/adapters/database/src/journal_review.rs
   ↓
effect owner or authorized recovery reader
```

## Scalability

No semantic limit is imposed on the number of valid operations or size of recoverable history by this design. Existing limits remain visible compatibility behavior; meter in-flight attempts and recovery reads explicitly and report a capacity or incomplete outcome.

## Determinism

Use stable identities and explicit ordering/versions; prohibit nondeterministic order from changing persisted meaning or amounts.

## Resource safety

Bound bounded execution and cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

## Errors

Keep stable retry identity; return a typed conflict on divergent input and Unknown on incomplete evidence.

## Serialization

Encode scoped stable identity, stage and schema revision, source cut and receipt separately. Never substitute a default value for missing evidence.

Keep canonical request bytes/digest, versions, original key and owner receipt separate from transport status.

## Testing

Proposed acceptance IDs SR04, SR09 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Verify crash before commit, lost reply after commit, and equivalent replay without duplicate effect. New or proposed checks are NotRun unless qualifying results are identified below.

J05: two equivalent submissions leave only one consumption and return the same proven receipt. Proposed fixture; NotRun.


---




---

## F0620 · rust/crates/adapters/database/src/journal_review.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/journal_review.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/journal_review.rs.md)

Source Git blob: c8fbfa72b7383ace785b849998d056bc006f5814. Companion SHA-256: c1f2047339c418b4dd6ae1b2b7756baf7fa55909c70b177504f1a97f4193f657.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/Cargo.toml): vimbai_store. Review type: source module. Static source verified; runtime NotRun.

#### Review anchors

- [const VOTE_ADMISSION_FIELD, L14](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/journal_review.rs#L14)
- [fn attach_vote_admission, L16](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/journal_review.rs#L16)
- [fn lock_hosted_review, L32](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/journal_review.rs#L32)

#### Implementation boundary

**Preserve:** Require exact transaction fence, owner readback and verified archive bytes before target activation.

**Protected execution and recovery:** Prove durable outcome under the owner, same original key under lost reply and no implicit writer or grants on restore; profile lifecycles share the same owner fence.

**Evidence required:** Prove the document/receipt belongs to the exact original operation, scope, amount/precision and effect owner. On an applicable write check durable before/after, duplicate and uncertainty under same ID; a successful response does not prove effect.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
