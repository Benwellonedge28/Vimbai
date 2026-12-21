# realtime.rs design contract

**Contract:** TRUST8-029 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/application/src/realtime.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Coordinate authorized Book subscription using independent effect/store/transport ownership and revalidate before protected release.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

RealtimeAuthorityChanged prevents payload and no new effect. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-029-A1

Revoke membership after enqueue; no delivery to prior listener. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 111 readiness rider: Do not infer realtime delivery from calculation route

[Review scope](../../../../review/BATCH-111-WORKER-EVENT-SYNC-PACKET.md). Existing design and scoped repository observations reconciled in this worker, event and sync packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `5b85f0690edd0d345bfcbeecce77d3d0a9ac72b9`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Application delegates calculations; portfolio/report owners qualify publication

**Typed input and preconditions:** Pinned pure delegation of NPV, IRR, depreciation and amortization; method revision, numeric inputs and scenario ID..

**Required result:** Preserve route semantics and pure no-write contract, labeling qualified mathematical result independently of worker schedule or bus delivery.

**Failure/no-effect boundary:** Realtime name does not imply subscription, journal or runtime alert. No duplicate arithmetic implementation in application facade.

**Acceptance cases (NotRun):**

- B111-09-A: Synthetic calculation returns compatible value with zero outbox and journal writes.
- B111-09-B: Expired or unsupported method on qualified route returns failure without registering background work.


---

## Candidate 108: source-anchored implementation readiness

# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/application/src/realtime.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/application/src/realtime.rs). Start at the pinned review anchor **fn npv**, line 22; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/crates/application/src/realtime.rs:32` (`pub fn depreciation_schedule(payload: &Value) -> Result<Value, StoreError> {`): The realtime surface exposes a depreciation calculation function delegating to a domain calculation owner.

Revision 51 source observation at 2187ba166dcc (blob 5b85f0690edd0d345bfcbeecce77d3d0a9ac72b9): Application has a separate realtime calculation module.

Proposed readiness behavior: Calculated figures do not prove old operational service is live; protect exact request contracts and explicit result maturity.

Preserve pinned shape and ownership; do not infer a product feature from the path or a name match. File-specific preservation: Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

Reconciliation rule: Preserve requested schedule input revision and output owner reference independently from actual asset register or ledger evidence; a calculated schedule is not a posted asset charge.

# Integration

```text
qualified upstream component input
   ↓
rust/crates/application/src/realtime.rs
   ↓
declared downstream component or operator
```

# Scalability

No semantic limit is imposed on the supported workload described by this file by this design. Existing limits remain visible compatibility behavior; meter work admitted by the interface explicitly and report a capacity or incomplete outcome.

# Determinism

Use stable identities and explicit ordering/versions; prohibit nondeterministic order from changing persisted meaning or amounts.

# Resource safety

Bound bounded execution and cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

# Errors

Report unsupported, invalid or incomplete inputs distinctly; do not convert an unchecked outcome into success.

# Serialization

Record deployment role, actual artifact/config generations, target profile, cutoff and typed evidence independently. Redact secrets and protected identifiers.

Use the published format if the file defines one; otherwise introduce no new persisted/wire format.

# Testing

File-specific proposed acceptance (NotRun): Provide synthetic schedule request S with calculated response and no asset-owner receipt; preserve input/output references and no qualified issued or posted record.

Proposed acceptance IDs GW06, GW11 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Pin the actual entry point and compare one valid and one rejected or unavailable baseline case. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F0663 · rust/crates/application/src/realtime.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/application/src/realtime.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/application/src/realtime.rs.md)

Source Git blob: 5b85f0690edd0d345bfcbeecce77d3d0a9ac72b9. Companion SHA-256: 08a5ac27f2395de9e1dcb4d319f5bae03db0c6ef51be770385d178f6f5321271.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/application/Cargo.toml): vimbai_calculation_surface. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [fn npv, L22](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/application/src/realtime.rs#L22)
- [fn irr, L27](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/application/src/realtime.rs#L27)
- [fn depreciation_schedule, L32](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/application/src/realtime.rs#L32)

Local test declarations located: 1; not executed by this card.

### Implementation boundary

**Preserve:** Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

**Component review only:** Verify an actual profile consumer before adding branch-specific behavior; otherwise preserve existing component rules. Path presence is not evidence a profile calls this file.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
