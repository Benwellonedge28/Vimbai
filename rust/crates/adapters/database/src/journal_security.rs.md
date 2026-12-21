# journal_security.rs design contract

**Contract:** TRUST7-012 · **Owner lane:** Database adapter · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/journal_security.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Verify scope, policy and current generation at journal persistence boundary, no role inference.

## Boundary and compatibility

The adapter enforces approved scoped persistence and conditional barriers. It cannot mint authority, decide accounting policy, or author a financial effect independently. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

JournalAuthorityStale causes zero append. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-012-A1

Revoke between review and serialization, no new accepted receipt. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 111 readiness rider: Bind current authorization to one scoped command digest

[Review scope](../../../../../review/BATCH-111-WORKER-EVENT-SYNC-PACKET.md). Existing design and scoped repository observations reconciled in this worker, event and sync packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `f8fe7b00e549db25025228c68e17d0a60d21ecc4`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Security decision and journal commit boundary

**Typed input and preconditions:** Book, maker, authority revision, exact command hash and operation digest with optional approval and attachment; pinned binds approvals and separate evidence..

**Required result:** Maintain command/effect binding across resume; change to draft requires new decision under current policy.

**Failure/no-effect boundary:** A compatible business label or old approval is not valid for a changed payload.

**Acceptance cases (NotRun):**

- B111-16-A: Unchanged authorized command applies according to exact scoped evidence.
- B111-16-B: Regular draft revision before dispatch refuses outside original approval and no new post.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/crates/adapters/database/src/journal_security.rs:511](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/adapters/database/src/journal_security.rs#L511).

Observed source: The pinned type represents a verified-review result as a separate structure; this declaration alone provides no evidence that a particular review or transaction executed.

Required boundary: A journal security summary distinguishes externally reported review/decision evidence from independently observed owner commitment; a storage outcome cannot manufacture approval and a review status cannot imply posting. Preserve SR09 NotRun.

**File-specific proposed acceptance (NotRun):** An inert review summary has supplied verified-review descriptor but no owner receipt. Keep review and commitment states separate, no authorization, record reads or transaction.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/adapters/database/src/journal_security.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/journal_security.rs). Start at the pinned review anchor **struct JournalSecurityGuard**, line 13; an anchor is not a verified runtime effect.

## Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

## Invariants

Revision 44 source observation at 2187ba166dcc (blob f8fe7b00e549db25025228c68e17d0a60d21ecc4): Adapter has a native store module for protected journal security.

Proposed protected behavior: Persist the decision proof with owner commit, never synthesize approval from successful storage.

Compare original key and digest at the owner. Unknown is not a rejection; no grant or writer activation on restore. File-specific preservation: Require exact transaction fence, owner readback and verified archive bytes before target activation.

Protected mutation depends on current scoped authority evidence bound to the effect, not an earlier authorization check in another transaction. Replay disclosure uses separately current read eligibility.

## Integration

```text
scoped command, original key and immutable request
   ↓
rust/crates/adapters/database/src/journal_security.rs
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

J04: alter current authority between admission and commit; require a typed refusal and no journal or approval consumption. Proposed fixture; NotRun.


---




---

## F0621 · rust/crates/adapters/database/src/journal_security.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/journal_security.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/journal_security.rs.md)

Source Git blob: f8fe7b00e549db25025228c68e17d0a60d21ecc4. Companion SHA-256: 66c41ba5276a68c2e29170b5aa06e5a07e776c3e2d67754571d62992954cf851.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/Cargo.toml): vimbai_store. Review type: source module. Static source verified; runtime NotRun.

#### Review anchors

- [struct JournalSecurityGuard, L13](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/journal_security.rs#L13)
- [fn from_authorised_command, L33](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/journal_security.rs#L33)
- [fn with_acknowledged_warning, L79](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/journal_security.rs#L79)

#### Implementation boundary

**Preserve:** Require exact transaction fence, owner readback and verified archive bytes before target activation.

**Protected execution and recovery:** Prove durable outcome under the owner, same original key under lost reply and no implicit writer or grants on restore; profile lifecycles share the same owner fence.

**Evidence required:** Prove the document/receipt belongs to the exact original operation, scope, amount/precision and effect owner. On an applicable write check durable before/after, duplicate and uncertainty under same ID; a successful response does not prove effect.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
