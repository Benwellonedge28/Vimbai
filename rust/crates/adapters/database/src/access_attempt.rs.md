# access_attempt.rs design contract

**Contract:** TRUST6-001 · **Owner lane:** Database adapter · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/access_attempt.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Persist minimal scoped attempt evidence separately from permission and outcome; no raw credentials or payload.

## Boundary and compatibility

The adapter enforces approved scoped persistence and conditional barriers. It cannot mint authority, decide accounting policy, or author a financial effect independently. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

MandatoryAttemptEvidenceUnavailable does not become success. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-001-A1

Safe denial recorded with reason class while actor gains no future permit. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/crates/adapters/database/src/access_attempt.rs:7](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/adapters/database/src/access_attempt.rs#L7).

Observed source: The pinned module exposes a mutation-rejection entry point for access-attempt records. This source anchor is not a runtime test or permission.

Required boundary: Read-side access-attempt evidence distinguishes original attempt identifier, recorded outcome and denied mutation status; audit recording does not grant access or authorize editing original evidence.

**File-specific proposed acceptance (NotRun):** Two inert report descriptors reference one original attempt, one carrying a proposed edit marker. Preserve original report and unresolved/refused mutation disposition, no access attempt, actual record retrieval or write.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/adapters/database/src/access_attempt.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/access_attempt.rs). Start at the pinned review anchor **fn reject_mutation**, line 7; an anchor is not a verified runtime effect.

## Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

## Invariants

Compare original key and digest at the owner. Unknown is not a rejection; no grant or writer activation on restore. File-specific preservation: Require exact transaction fence, owner readback and verified archive bytes before target activation.

## Integration

```text
scoped command, original key and immutable request
   ↓
rust/crates/adapters/database/src/access_attempt.rs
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

Keep canonical request bytes/digest, versions, original key and owner receipt separate from transport status.

## Testing

Verify crash before commit, lost reply after commit, and equivalent replay without duplicate effect. New or proposed checks are NotRun unless qualifying results are identified below.


---




---

## F0608 · rust/crates/adapters/database/src/access_attempt.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/access_attempt.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/access_attempt.rs.md)

Source Git blob: 61a213e2c174886010278b04947bcd0fb5bf7974. Companion SHA-256: 42a870b3b27142c6d09f671f3c369c275ab866e734660c797bd2cb7cbbafb81d.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/Cargo.toml): vimbai_store. Review type: source module. Static source verified; runtime NotRun.

#### Review anchors

- [fn reject_mutation, L7](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/access_attempt.rs#L7)
- [fn require_restore_match, L17](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/access_attempt.rs#L17)

#### Implementation boundary

**Preserve:** Require exact transaction fence, owner readback and verified archive bytes before target activation.

**Protected execution and recovery:** Prove durable outcome under the owner, same original key under lost reply and no implicit writer or grants on restore; profile lifecycles share the same owner fence.

**Evidence required:** Check the qualified same-scope path, missing/expired authority refusal and forbidden cross-scope disclosure. Keep decision, execution and recorded evidence separate. No new fallback from absence.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
