# journal_admission.rs design contract

**Contract:** TRUST6-010 · **Owner lane:** Database adapter · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/journal_admission.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Bind accepted Book and exact journal payload plus current preconditions at commit boundary.

## Boundary and compatibility

The adapter enforces approved scoped persistence and conditional barriers. It cannot mint authority, decide accounting policy, or author a financial effect independently. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

JournalFenceStale leaves no accepted journal. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-010-A1

Revoke qualification after stage before owner conditional write, then verify no committed receipt. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 111 readiness rider: Validate effective Book ownership and membership at commit

[Review scope](../../../../../review/BATCH-111-WORKER-EVENT-SYNC-PACKET.md). Existing design and scoped repository observations reconciled in this worker, event and sync packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `55cef9dfd2b23203a041e7370e107d1e6f88bc9f`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Tenancy authorities provide evidence; store checks fence

**Typed input and preconditions:** Organization or direct Sync membership, current generation, Book and operation evidence; pinned record fences compare scoped stored fields..

**Required result:** Recheck chosen applicable owner path in durable admission, honoring unchanged membership only when it remains authoritative.

**Failure/no-effect boundary:** No fallback to formerly valid evidence after ownership change.

**Acceptance cases (NotRun):**

- B111-15-A: Current active organization membership supports the applicable attached Book route.
- B111-15-B: Scope ownership changes between planning and admission; stale evidence produces no journal or reroute.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/crates/adapters/database/src/journal_admission.rs:84](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/adapters/database/src/journal_admission.rs#L84).

Observed source: The pinned admission structure distinguishes a source-supplied admission record; existence of a typed fence is not independent proof of posting or approval.

Required boundary: A journal-admission evidence summary retains original operation reference and external precondition/decision edition separately from durable owner effect. Missing commitment evidence remains unknown. Preserve SR04 NotRun.

**File-specific proposed acceptance (NotRun):** Two fabricated admission summaries share original ID but different recorded review editions; no owner commitment receipt is present. Preserve distinct editions, unknown effect and no journal writes.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/adapters/database/src/journal_admission.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/journal_admission.rs). Start at the pinned review anchor **struct JournalRecordFence**, line 11; an anchor is not a verified runtime effect.

## Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

## Invariants

Revision 45 source observation at 2187ba166dcc (blob 55cef9dfd2b23203a041e7370e107d1e6f88bc9f): Store carries explicit journal admission fences.

Proposed protected behavior: Compare authoritative versions transactionally before committing effect and receipt; mismatch yields no posting.

Revision 44 source observation at 2187ba166dcc (blob 55cef9dfd2b23203a041e7370e107d1e6f88bc9f): JournalAdmissionFence binds preconditions for native journal transactions.

Proposed protected behavior: Validate owner and scope epoch inside the commit boundary; retry cannot substitute previously detached Book scope.

Revision 21, source observation at 2187ba166dcc (Git blob 55cef9dfd2b23203a041e7370e107d1e6f88bc9f): JournalAdmissionFence records evidence from these four authorities; JournalRecordFence validates record identity and Book in addition to captured fields.

Proposed protected behavior: Verify fences plus action-specific obligations at the durable mutation boundary. Rejected stale evidence has no journal, invitation, cursor or bookkeeping side effects. For ownership changes add monotonic generation checks to distinguish change-away-and-back from never changed.

Compare original key and digest at the owner. Unknown is not a rejection; no grant or writer activation on restore. File-specific preservation: Require exact transaction fence, owner readback and verified archive bytes before target activation.

Evaluate the authoritative period and any record/availability fences where the journal commits. A separate preflight read is not sufficient when another writer can change the state.

## Integration

```text
scoped command, original key and immutable request
   ↓
rust/crates/adapters/database/src/journal_admission.rs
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

Keep scope, canonical effect digest, authority revision and proof type distinct. Exclude secrets and raw claims from evidence projections.

Encode scoped stable identity, stage and schema revision, source cut and receipt separately. Never substitute a default value for missing evidence.

Protected representation: Record identity, expected revision and scoped admission fingerprint. Preserve a versioned protocol so legacy evidence cannot be mistaken for the proposed generation-aware fence.

Keep canonical request bytes/digest, versions, original key and owner receipt separate from transport status.

## Testing

Proposed acceptance IDs TA04, TA09, TA13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs SR04 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs BT03, BT04, BT07, BT16 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Verify crash before commit, lost reply after commit, and equivalent replay without duplicate effect. New or proposed checks are NotRun unless qualifying results are identified below.

J03: close and append at the same observed revision; only an allowed ledger history survives. Proposed fixture; NotRun.


---




---

## F0618 · rust/crates/adapters/database/src/journal_admission.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/journal_admission.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/journal_admission.rs.md)

Source Git blob: 55cef9dfd2b23203a041e7370e107d1e6f88bc9f. Companion SHA-256: ae1efef09ef38f15472b767ab02cd8f9167812ee312adc895e9da7358b429498.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/Cargo.toml): vimbai_store. Review type: source module. Static source verified; runtime NotRun.

#### Review anchors

- [struct JournalRecordFence, L11](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/journal_admission.rs#L11)
- [fn from_platform, L19](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/journal_admission.rs#L19)
- [fn from_book, L27](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/journal_admission.rs#L27)

Local test declarations located: 1; not executed by this card.

#### Implementation boundary

**Preserve:** Require exact transaction fence, owner readback and verified archive bytes before target activation.

**Protected execution and recovery:** Prove durable outcome under the owner, same original key under lost reply and no implicit writer or grants on restore; profile lifecycles share the same owner fence.

**Evidence required:** Prove the document/receipt belongs to the exact original operation, scope, amount/precision and effect owner. On an applicable write check durable before/after, duplicate and uncertainty under same ID; a successful response does not prove effect.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
