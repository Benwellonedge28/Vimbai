# Legacy lease estimate and placeholders

Pinned source: [rust/crates/calculations/ifrs/src/lease_management.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/ifrs/src/lease_management.rs). Git blob `78deda27cdf28e680d18e591bdd06f357d2246e3`.

**Observed at the pin.** calculate discounts inputs, equalizes liability and ROU and splits five buckets evenly; process_payment models 70/30 principal/interest and fixed remaining100000.

**Implementation and preservation contract.** Retain old wire values but do not treat as contractual schedule, payment event or balance.

**Acceptance and floor.** USD1000 outputs700/300, remaining100000; vary payment to show fixed balance; empty schedule branch separate.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).


---

## Candidate 104: source-anchored implementation readiness

# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/calculations/ifrs/src/lease_management.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/ifrs/src/lease_management.rs). Start at the pinned review anchor **fn round2**, line 16; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/crates/calculations/ifrs/src/lease_management.rs:16` (`fn round2(`): The lease-management calculation module defines a separate two-decimal compatibility helper.

Revision 58 source observation at 2187ba166dcc (blob 78deda27cdf28e680d18e591bdd06f357d2246e3): Public calculate and process_payment are calculation functions.

Proposed qualified behavior: Treat processed result as projected allocation; actually consumed only from independent payment, application and posting proof, with no auto-expensing accrued amounts.

Revision 52 source observation at 2187ba166dcc (blob 78deda27cdf28e680d18e591bdd06f357d2246e3): Lease management is separate from asset custody.

Proposed readiness behavior: Do not mark equipment returned on financial termination without independently verified custody event.

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

Reconciliation rule: Preserve underlying schedule input identity and displayed rounding scale independently of calculated output fields; a calculated schedule is not a posted or settled obligation.

# Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/calculations/ifrs/src/lease_management.rs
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

Encode versioned asset or component identity, exact units and effective cut, and keep observed, calculated and posted states distinguishable.

Carry stable scope, exact units/amounts and immutable source/cut revisions. Separate physical, contractual and financial receipts.

Preserve Common exact values, currency, basis and evidence IDs; distinguish zero, absent, invalid and withheld.

# Testing

File-specific proposed acceptance (NotRun): Mock two schedule calculation requests with distinct input record identities and equal displayed values; retain both input references and no verified consumption or settlement.

Proposed acceptance IDs ASR07, ASR08 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs OP05, OP09 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F0761 · rust/crates/calculations/ifrs/src/lease_management.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/ifrs/src/lease_management.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/ifrs/src/lease_management.rs.md)

Source Git blob: 78deda27cdf28e680d18e591bdd06f357d2246e3. Companion SHA-256: a9c6cc6fa1e49b33685573f99960e3577b18dd81d3d19e2f05ec554ffbb91e1c.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/ifrs/Cargo.toml): vimbai_ifrs. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [fn round2, L16](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/ifrs/src/lease_management.rs#L16)
- [fn number, L20](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/ifrs/src/lease_management.rs#L20)
- [fn present_value, L29](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/ifrs/src/lease_management.rs#L29)

Local test declarations located: 4; not executed by this card.

### Implementation boundary

**Preserve:** Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
