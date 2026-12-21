# lib.rs design contract

**Contract:** TRUST9-027 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/store-move/src/lib.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Separate source/target staging, verified parity and approved cutover authority. Protect original source until known exact result.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

StoreMoveAuthorityUnknown does not activate target. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-027-A1

Lose cutover response after possible effect: resolve exact original attempt, never open two writers. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 105 readiness rider: Separate planning and parity from routing authority

[Review scope](../../../../review/BATCH-105-MIGRATION-ACTIVATION-PACKET.md). Existing design and scoped repository observations reconciled in this migration and activation packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `a5d89f852eb6ad0a34f52fadde694166acf2c89d`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Store Move owns staged copy evidence; deployment owner switches authorized routes.

**Typed input and preconditions:** MoveId, source/destination identity without credentials, Cut, KindCoverage, MappingRevision, EmptyReservation and DestinationGeneration.

**Required result:** Verify compatible capabilities and reserve logically isolated target under expected generation. Copy from one identified cut, read target back, prove full parity and return ReadyForActivation only; never switch traffic from this evidence alone.

**Failure/no-effect boundary:** Existing cutover and repeated dump do not bind one immutable cut; differences.empty is not completeness. Preserve legacy flags on compatibility path only.

**Acceptance cases (NotRun):**

- B105-01-A: Source advances from cut 100 to 101 after staging; activation cannot use proof for 100 until final covered cut is tested.
- B105-01-B: Another process changes target generation between planning and resume: no activation or extra target writes under stale reservation.


---

## Candidate 106: source-anchored implementation readiness

# Ownership

This file owns declared module wiring and exports in [`rust/apps/store-move/src/lib.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/store-move/src/lib.rs). Start at the pinned review anchor **enum Store**, line 20; an anchor is not a verified runtime effect.

# Does not own

This file does not own the business, storage, policy, or arithmetic guarantees delegated to its children. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/apps/store-move/src/lib.rs:177` (`pub struct Receipt {`): The utility defines a receipt record separately from its Store representation.

Separate accepted input, owner result and projected status; keep existing reader/adapter compatibility. File-specific preservation: Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

Reconciliation rule: Receipt metadata retains associated source and destination record identity and independent comparison evidence, and a receipt type alone cannot imply actual migration execution.

# Integration

```text
provider input or owner evidence
   ↓
rust/apps/store-move/src/lib.rs
   ↓
qualified view or downstream adapter
```

# Scalability

No semantic limit is imposed on provider result size or supported workload cardinality by this design. Existing limits remain visible compatibility behavior; meter window, output, and retry work explicitly and report a capacity or incomplete outcome.

# Determinism

Pin provider/config selection and registration ordering; reject ambiguity before exposing the composition.

# Resource safety

Bound dependency setup and startup cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

# Errors

Distinguish unavailable provider, unsupported shape, incomplete data and an explicit refusal.

# Serialization

Expose delegated versioned types; do not create a second serialization authority.

# Testing

File-specific proposed acceptance (NotRun): Provide a mock migration proposal record and absent verified comparison result; display proposal reference, no qualified receipt status and no actual transfer.

Check module exposure, missing/ambiguous dependency refusal, and supported provider composition. Compare unchanged legacy output with an unavailable provider or incomplete cut; verify no false success. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F0594 · rust/apps/store-move/src/lib.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/store-move/src/lib.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/store-move/src/lib.rs.md)

Source Git blob: a5d89f852eb6ad0a34f52fadde694166acf2c89d. Companion SHA-256: 2ffc8e60a4630045a1ef4067dccdb7c5d606cbf1356e225c60b991a213f6a857.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/store-move/Cargo.toml): vimbai_store_move. Review type: module or composition root. Static source verified; runtime NotRun.

### Review anchors

- [enum Store, L20](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/store-move/src/lib.rs#L20)
- [fn open, L28](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/store-move/src/lib.rs#L28)
- [fn graph, L52](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/apps/store-move/src/lib.rs#L52)

### Implementation boundary

**Preserve:** Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

**View and provider compatibility:** Treat the descriptor/alias as a view or routing hint, not authority. Exercise unchanged legacy route, hidden unsupported action, current authorized scope and wrong-profile denial.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
