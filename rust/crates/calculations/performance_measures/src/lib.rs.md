# Performance measure module exports

Pinned source: [rust/crates/calculations/performance_measures/src/lib.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/performance_measures/src/lib.rs). Git blob `aa616326dbfc8c4b42f3d4f842d501213f92231e`.

**Observed at the pin.** Exports controls, scorecard, profit, realization, inventory and FX functions; shared numeric helpers come from Common.

**Implementation and preservation contract.** Keep exports and no state/clock I/O; callers supply dates. Do not introduce another numeric authority or treat module export as mounted API.

**Acceptance and floor.** Compile all existing import paths and compare public wire parity fixtures independently of routed capability.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-096-CALCULATIONS-COVERAGE.md).


---

## Candidate 103: source-anchored implementation readiness

# Ownership

This file owns declared module wiring and exports in [`rust/crates/calculations/performance_measures/src/lib.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/performance_measures/src/lib.rs). Start at the pinned review anchor **mod controls**, line 9; an anchor is not a verified runtime effect.

# Does not own

This file does not own the business, storage, policy, or arithmetic guarantees delegated to its children. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/crates/calculations/performance_measures/src/lib.rs:11` (`pub mod inventory;`): The performance measures facade exports inventory alongside profit and other metric modules.

Revision 55 source observation at 2187ba166dcc (blob aa616326dbfc8c4b42f3d4f842d501213f92231e): Exports controls, FX, inventory, profit, realizable and scorecards.

Proposed qualified behavior: Return method and applicability metadata with reasoned failures instead of reusing one readiness status across measures.

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

Reconciliation rule: Keep inventory metric provenance and profit measures separate from owner operational record evidence; facade exports cannot promote calculation to posted valuation.

# Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/calculations/performance_measures/src/lib.rs
   ↓
authorized domain or financial reader
```

# Scalability

No semantic limit is imposed on record count, amount precision or legitimate financial activity by this design. Existing limits remain visible compatibility behavior; meter calculation work and evidence materialization explicitly and report a capacity or incomplete outcome.

# Determinism

Pin provider/config selection and registration ordering; reject ambiguity before exposing the composition.

# Resource safety

Bound dependency setup and startup cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

# Errors

Reject unknown currency, incomplete basis and unsupported conversion instead of substituting zero or a fixed rate.

# Serialization

Encode amounts with exact units and basis, and keep scoped revisions, evidence kinds and receipt states distinct.

Expose delegated versioned types; do not create a second serialization authority.

# Testing

File-specific proposed acceptance (NotRun): Mock inventory metric available and profit metric unavailable; preserve the independent module result states without inferring stock or ledger changes.

Proposed acceptance IDs BPX13, BPX14 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Check module exposure, missing/ambiguous dependency refusal, and supported provider composition. Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F0781 · rust/crates/calculations/performance_measures/src/lib.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/performance_measures/src/lib.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/performance_measures/src/lib.rs.md)

Source Git blob: aa616326dbfc8c4b42f3d4f842d501213f92231e. Companion SHA-256: 8ed48e8990fc8ab219b81c7af5a1bd130568979171145bb90836df60baebb683.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/performance_measures/Cargo.toml): vimbai_performance_measures. Review type: module or composition root. Static source verified; runtime NotRun.

### Review anchors

- [mod controls, L9](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/performance_measures/src/lib.rs#L9)
- [mod fx, L10](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/performance_measures/src/lib.rs#L10)
- [mod inventory, L11](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/performance_measures/src/lib.rs#L11)

### Implementation boundary

**Preserve:** Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
