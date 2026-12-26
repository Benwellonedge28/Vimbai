# Clock fallback helper

Pinned source: [rust/crates/common/src/clock.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/common/src/clock.rs). Git blob `2858d2374a63c5dc1ac3c868957adfd5762f9af5`.

**Observed at the pin.** unix_seconds and unix_microseconds expose optional wall-clock values; moment is for stamping inputs with no explicit time.

**Implementation and preservation contract.** Keep real-clock stamping separate from deterministic economic calculation and injected fixture time; elapsed and ordering assumptions require independent clocks.

**Acceptance and floor.** Epoch conversions, absent versus supplied timestamp caller tests, and no requirement of monotonic wall clock.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).


---

## Candidate 104: source-anchored implementation readiness

# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/common/src/clock.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/common/src/clock.rs). Start at the pinned review anchor **fn unix_seconds**, line 10; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/crates/common/src/clock.rs:10` (`fn unix_seconds(`): The common clock module exposes a separate function for reading wall-clock seconds.

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

Reconciliation rule: Keep externally supplied observation time and generated metadata timestamp separate from wall-clock availability, preserving a typed unavailable clock read rather than substituting epoch.

# Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/common/src/clock.rs
   ↓
authorized domain or financial reader
```

# Scalability

No semantic limit is imposed on record count, amount precision or legitimate financial activity by this design. Existing limits remain visible compatibility behavior; meter calculation work and evidence materialization explicitly and report a capacity or incomplete outcome.

# Determinism

Use stable identities and explicit ordering/versions; prohibit nondeterministic order from changing persisted meaning or amounts.

# Resource safety

Bound bounded execution and cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

# Errors

Reject unknown currency, incomplete basis and unsupported conversion instead of substituting zero or a fixed rate.

# Serialization

Preserve Common exact values, currency, basis and evidence IDs; distinguish zero, absent, invalid and withheld.

# Testing

File-specific proposed acceptance (NotRun): Inject mock unavailable clock and explicit time in separate cases; first reports unavailable and second exact supplied timestamp, with no epoch value inferred for first.

Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F0861 · rust/crates/common/src/clock.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/common/src/clock.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/common/src/clock.rs.md)

Source Git blob: 2858d2374a63c5dc1ac3c868957adfd5762f9af5. Companion SHA-256: c39445cb992d9f4631f8fdc01b0e43835dbfaeae6b9d9db7ab0b70afeef35fa0.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/common/Cargo.toml): vimbai_common. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [fn unix_seconds, L10](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/common/src/clock.rs#L10)
- [fn unix_microseconds, L18](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/common/src/clock.rs#L18)
- [fn moment, L26](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/common/src/clock.rs#L26)

Local test declarations located: 1; not executed by this card.

### Implementation boundary

**Preserve:** Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.

---

## Reconciled contract: clock.rs — implementation contract

> Merged unchanged from the former design overlay. The source has changed since it was written, so check its statements about existing behaviour against the code first. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.

## clock.rs — implementation contract

Commit `0801fdb6807c99f985a6a8ace878cf9de42345c6`, blob `7d656493ea94c194df5e14d12ef5bfac27a9383e`. Complete source inspected. D2 candidate; proposed interfaces, unclaimed local draft.

### Authority and observed behavior
moment returns wall-clock seconds as f64, maps pre-epoch/error to zero. Test assumes 2020–2100 and consecutive wall-clock monotonicity, neither a durable contract. Request-provided time is not trusted security time.

### Proposed contract
`Clock` provider exposes `wall_now() -> Result<WallReading, ClockError>` and `monotonic_now() -> Result<MonotonicTick, ClockError>`; wall reading carries checked signed integer epoch representation, uncertainty, source and trust status; monotonic tick bound to process/boot identity and used only for elapsed duration. Explicit `BusinessDate` supplied by caller remains distinct from trusted event time. Persisted transaction order comes from storage sequence, never wall time. Security authority defines acceptable uncertainty, expiry and rollback policy; no independent identity clock policy here. Inject provider into services, use fixed deterministic test clock. Convert SystemTime before/after epoch with checked signed arithmetic; do not map error to zero. Detect rollback against trusted persisted watermark where policy requires, return degraded trust and refuse sensitive operations when uncertainty exceeds policy. Offline trusted local provider supported; no compulsory remote time service. Restore epoch prevents replay of old authorization state; storage owns durable watermark.

### Integration and migration
Reconcile platform identity clock and database columns now_seq with common types; retain legacy moment only for nonsecurity display until consumers migrated. Time serialization versioned, exact integers or canonical timestamp string; no floating-point ordering. No hardcoded calendar year validity range. Safe Rust, no panics, no global mutable test clock. Health reports uncertainty and unavailable status, not fabricated timestamp.

### Acceptance criteria
1. Pre-epoch time represented or explicitly rejected, never zero fallback.
2. Clock rollback detected under security policy.
3. Monotonic ticks cannot be compared across boot identities.
4. Elapsed duration independent of wall-clock adjustment.
5. Deterministic test clock supports replay.
6. Untrusted request time cannot authorize expiry.
7. Concurrent events ordered by storage sequence.
8. Offline uncertainty and unavailable clock produce explicit outcomes.
