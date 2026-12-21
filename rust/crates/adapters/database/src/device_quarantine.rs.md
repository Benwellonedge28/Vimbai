# device_quarantine.rs design contract

**Contract:** TRUST6-006 · **Owner lane:** Database adapter · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/device_quarantine.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Persist scoped quarantine, evidence, generation and authorized release; history remains independent from new admission.

## Boundary and compatibility

The adapter enforces approved scoped persistence and conditional barriers. It cannot mint authority, decide accounting policy, or author a financial effect independently. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

DeviceReleaseUnqualified leaves current barrier. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-006-A1

Earlier receipt stays valid while unqualified later request cannot commit. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/crates/adapters/database/src/device_quarantine.rs:12](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/adapters/database/src/device_quarantine.rs#L12).

Observed source: The pinned type declares distinct reason variants; the representation is a source fact, not an actual quarantine or device-control instruction.

Required boundary: A read-side quarantine summary preserves declared reason category, original device reference and independently reported terminal outcome. An observed restored record does not indicate reactivation. Preserve proposed OF05 and SR08 NotRun.

**File-specific proposed acceptance (NotRun):** An inert descriptor lists a reported quarantine reason and pending outcome; a second historical record has externally confirmed marker. Preserve the separate dispositions, no device or access changes.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/adapters/database/src/device_quarantine.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/device_quarantine.rs). Start at the pinned review anchor **enum DeviceQuarantineReason**, line 12; an anchor is not a verified runtime effect.

## Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

## Invariants

Revision 49 source observation at 2187ba166dcc (blob aed171ff09815feaf3690602e97e6856c769d0f5): Device quarantine commits terminal state with Book evidence.

Proposed protected behavior: Retain historical confirmed effects while blocking stale new writes; no reactivation solely by restoring local state.

Revision 45 source observation at 2187ba166dcc (blob aed171ff09815feaf3690602e97e6856c769d0f5): Device quarantine commit includes Book-scoped evidence.

Proposed protected behavior: A contained device cannot use cached old lease; independent previous effects remain auditable.

Revision 44 source observation at 2187ba166dcc (blob aed171ff09815feaf3690602e97e6856c769d0f5): Quarantine commits terminal state and Book-scoped proof together.

Proposed protected behavior: Expose contained state only with durable confirmation; prior committed receipts survive and no new write uses stale fence.

Compare original key and digest at the owner. Unknown is not a rejection; no grant or writer activation on restore. File-specific preservation: Require exact transaction fence, owner readback and verified archive bytes before target activation.

## Integration

```text
scoped command, original key and immutable request
   ↓
rust/crates/adapters/database/src/device_quarantine.rs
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

Carry scoped original ID, committed source version, exact quantity/unit or decimal/currency, and separate typed evidence for each owner effect.

Keep scope, canonical effect digest, authority revision and proof type distinct. Exclude secrets and raw claims from evidence projections.

Encode scoped stable identity, stage and schema revision, source cut and receipt separately. Never substitute a default value for missing evidence.

Keep canonical request bytes/digest, versions, original key and owner receipt separate from transport status.

## Testing

Proposed acceptance IDs OF05, OF11 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs TA04, TA07 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs SR08, SR11 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Verify crash before commit, lost reply after commit, and equivalent replay without duplicate effect. New or proposed checks are NotRun unless qualifying results are identified below.


---




---

## F0614 · rust/crates/adapters/database/src/device_quarantine.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/device_quarantine.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/device_quarantine.rs.md)

Source Git blob: aed171ff09815feaf3690602e97e6856c769d0f5. Companion SHA-256: b829a1030a4f22668da8edbbc56b6489a5bc4d4d29d06abc6224a28d39613b03.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/Cargo.toml): vimbai_store. Review type: source module. Static source verified; runtime NotRun.

#### Review anchors

- [enum DeviceQuarantineReason, L12](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/device_quarantine.rs#L12)
- [fn code, L19](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/device_quarantine.rs#L19)
- [struct DeviceQuarantine, L28](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/adapters/database/src/device_quarantine.rs#L28)

#### Implementation boundary

**Preserve:** Require exact transaction fence, owner readback and verified archive bytes before target activation.

**Protected execution and recovery:** Prove durable outcome under the owner, same original key under lost reply and no implicit writer or grants on restore; profile lifecycles share the same owner fence.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
