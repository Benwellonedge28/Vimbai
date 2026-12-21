# protected_book_sharing.rs design contract

**Contract:** TRUST7-016 · **Owner lane:** Database adapter · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/protected_book_sharing.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Persist current Books/Security-approved recipient, Book generation and revision under expected authority.

## Boundary and compatibility

The adapter enforces approved scoped persistence and conditional barriers. It cannot mint authority, decide accounting policy, or author a financial effect independently. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

BookSharingProofStale prevents publication. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-016-A1

Revoke recipient before durable commit: no new access or sharing receipt. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/crates/adapters/database/src/protected_book_sharing.rs:22](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/adapters/database/src/protected_book_sharing.rs#L22).

Observed source: The pinned source exposes an invitation representation. Presence of invitation record metadata does not assert active membership, legitimate receipt or disclosure.

Required boundary: Invitation read-side evidence distinguishes original proposed invitation, externally recorded acceptance/receipt and independent membership qualification without exposing wrapped data or granting access. Preserve BT13 and SR07 NotRun.

**File-specific proposed acceptance (NotRun):** Two fabricated invitation summaries use same display label and distinct scopes; one acceptance marker is absent. Keep pending versus separately reported status without granting access or sending invitations.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/adapters/database/src/protected_book_sharing.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/protected_book_sharing.rs). Start at the pinned review anchor **const MEMBERSHIP**, line 12; an anchor is not a verified runtime effect.

## Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

## Invariants

Revision 45 source observation at 2187ba166dcc (blob d9b51f7160d5f3d1de7d0ac702a13c8d949400d5): Module groups protected invitation, wrapped key and receipt.

Proposed protected behavior: Exact replay preserves enrollment intent, not writer activation; different invite target must receive new authorization.

Revision 44 source observation at 2187ba166dcc (blob d9b51f7160d5f3d1de7d0ac702a13c8d949400d5): Adapter writes protected invitation, wrapped key and receipt as one operation.

Proposed protected behavior: A reissued package cannot overwrite prior invitation evidence; read rights do not enroll a writer.

Revision 21, source observation at 2187ba166dcc (Git blob d9b51f7160d5f3d1de7d0ac702a13c8d949400d5): The pinned storage contract bundles membership, wrapped key and receipt and uses a canonical versioned invitation payload.

Proposed protected behavior: Commit only after validating access fences and current wrap generation for the recipient. Either all required invitation effects are visible, or none are. On lost response, verify committed scope and payload equality before returning the receipt. Key wrapping does not itself grant posting authority.

Compare original key and digest at the owner. Unknown is not a rejection; no grant or writer activation on restore. File-specific preservation: Require exact transaction fence, owner readback and verified archive bytes before target activation.

## Integration

```text
scoped command, original key and immutable request
   ↓
rust/crates/adapters/database/src/protected_book_sharing.rs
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

Protected representation: Use canonical invitation input and separate immutable receipt; preserve references to the encrypted material without printing contents.

Keep canonical request bytes/digest, versions, original key and owner receipt separate from transport status.

## Testing

Proposed acceptance IDs TA06, TA07 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs SR07, SR08 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs BT13, BT14, BT15 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Verify crash before commit, lost reply after commit, and equivalent replay without duplicate effect. New or proposed checks are NotRun unless qualifying results are identified below.


---




---

## F0629 · rust/crates/adapters/database/src/protected_book_sharing.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/protected_book_sharing.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/protected_book_sharing.rs.md)

Source Git blob: d9b51f7160d5f3d1de7d0ac702a13c8d949400d5. Companion SHA-256: 1abc85d06b93eb5c33b5be1d2e8745473516c4a30c7006ea2fb43fe333cca9fd.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/Cargo.toml): vimbai_store. Review type: source module. Static source verified; runtime NotRun.

#### Review anchors

- [const MEMBERSHIP, L12](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/protected_book_sharing.rs#L12)
- [const METADATA, L13](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/protected_book_sharing.rs#L13)
- [const AUDIT, L14](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/protected_book_sharing.rs#L14)

#### Implementation boundary

**Preserve:** Require exact transaction fence, owner readback and verified archive bytes before target activation.

**Protected execution and recovery:** Prove durable outcome under the owner, same original key under lost reply and no implicit writer or grants on restore; profile lifecycles share the same owner fence.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
