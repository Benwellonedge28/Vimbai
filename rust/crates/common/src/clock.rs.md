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
