# journal_reversal.rs design contract

**Contract:** TRUST6-011 · **Owner lane:** Database adapter · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/journal_reversal.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Store exact linked reversal intent and scoped authority reference without rewriting original journal.

## Boundary and compatibility

The adapter enforces approved scoped persistence and conditional barriers. It cannot mint authority, decide accounting policy, or author a financial effect independently. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

ReversalEffectUnknown resolves original identity before advancing. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-011-A1

Lost response on reversal replay: one reversal and original posting immutable. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/crates/adapters/database/src/journal_reversal.rs:11](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/adapters/database/src/journal_reversal.rs#L11).

Observed source: The pinned type declares a reversal target; its declaration documents source linkage but not an independently committed reversal.

Required boundary: Reversal summary keeps original journal reference, distinct proposed correction identity and separate verified owner outcome; no local label rewrites original or proves commitment. Preserve SR09 and ML07 NotRun.

**File-specific proposed acceptance (NotRun):** An inert reversal draft points to original J1 and proposed correction J2 without verified effect receipt; retain both identities, pending correction and unchanged original metadata, no posting.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/adapters/database/src/journal_reversal.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/journal_reversal.rs). Start at the pinned review anchor **struct JournalReversalTarget**, line 11; an anchor is not a verified runtime effect.

## Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

## Invariants

Revision 46 source observation at 2187ba166dcc (blob f8788b5a1f2f4662cbc352bc40776b456e0f3059): Journal reversal target carries original reference.

Proposed protected behavior: Persist unique correction identity with independent owner proof and keep original available.

Revision 44 source observation at 2187ba166dcc (blob f8788b5a1f2f4662cbc352bc40776b456e0f3059): Target struct binds correction to a stamped original.

Proposed protected behavior: Original must remain visible and exact; prohibit a second conflicting reversal rather than editing original.

Compare original key and digest at the owner. Unknown is not a rejection; no grant or writer activation on restore. File-specific preservation: Require exact transaction fence, owner readback and verified archive bytes before target activation.

A reversal references its qualified original and has its own operation key; retain original journal, evidence and effective period even if the reversal response is lost.

## Integration

```text
scoped command, original key and immutable request
   ↓
rust/crates/adapters/database/src/journal_reversal.rs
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

Keep exact decimal text, currency, input digest, cut and durable effect proof distinct; compatibility values cannot qualify as exact.

Encode scoped stable identity, stage and schema revision, source cut and receipt separately. Never substitute a default value for missing evidence.

Keep canonical request bytes/digest, versions, original key and owner receipt separate from transport status.

## Testing

Proposed acceptance IDs ML07, ML09 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs SR04, SR09 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Verify crash before commit, lost reply after commit, and equivalent replay without duplicate effect. New or proposed checks are NotRun unless qualifying results are identified below.

J07: replay the same reversal and confirm one inverse effect and an unchanged original. Proposed fixture; NotRun.


---




---

## F0619 · rust/crates/adapters/database/src/journal_reversal.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/journal_reversal.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/journal_reversal.rs.md)

Source Git blob: f8788b5a1f2f4662cbc352bc40776b456e0f3059. Companion SHA-256: ba957c6f2e13a78099955c0f96f5234ba05ab4f289b296128826a6e7e0222ea3.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/Cargo.toml): vimbai_store. Review type: source module. Static source verified; runtime NotRun.

#### Review anchors

- [struct JournalReversalTarget, L11](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/journal_reversal.rs#L11)
- [fn from_verified_entry, L17](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/journal_reversal.rs#L17)
- [fn entry_id, L31](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/journal_reversal.rs#L31)

#### Implementation boundary

**Preserve:** Require exact transaction fence, owner readback and verified archive bytes before target activation.

**Protected execution and recovery:** Prove durable outcome under the owner, same original key under lost reply and no implicit writer or grants on restore; profile lifecycles share the same owner fence.

**Evidence required:** Prove the document/receipt belongs to the exact original operation, scope, amount/precision and effect owner. On an applicable write check durable before/after, duplicate and uncertainty under same ID; a successful response does not prove effect.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
