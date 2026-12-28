# Provision heuristic

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Possible payments. Address `provisions-contingencies-assess`.

| Rule | Where it is tested |
| --- | --- |
| A likely payment is booked at its best estimate, and an unlikely one is told; `movement` is what the books have to change | `a_likely_payment_is_booked_and_an_unlikely_one_is_told` |
| One nobody judged is not booked. It was before | `a_payment_nobody_judged_is_not_booked` |
| A legal claim without legal advice has to be looked at. The answer was not used before | `a_claim_needs_legal_advice` |
| Contingencies and taxes are added up | `contingencies_and_taxes_are_added_up` |
| An amount that cannot be read, or is below zero, is refused. It was zero before | `an_amount_that_cannot_be_read_is_refused` |

Pinned source: [rust/crates/calculations/ifrs/src/provisions.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/ifrs/src/provisions.rs). Git blob `140f822d28e5d63cfabd14fa4b9180ca62b10f48`.

**Observed at the pin.** assess recognizes positive estimate under probable flag default true; message object when no unrecognized entries; legal advice field not used as independent disclosure verification.

**Implementation and preservation contract.** Preserve default and sentinel wire shape; no independent posting or disclosure conclusion.

**Acceptance and floor.** Estimate100 with omitted or true probable shows same modeled result, explicit false differs, inspect empty-sentinel shape.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).


---

## Candidate 104: source-anchored implementation readiness

# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/calculations/ifrs/src/provisions.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/ifrs/src/provisions.rs). Start at the pinned review anchor **fn round2**, line 14; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/crates/calculations/ifrs/src/provisions.rs:14` (`fn round2(`): The provisions calculation module defines a numeric rounding routine used for calculated output representation.

Revision 58 source observation at 2187ba166dcc (blob 140f822d28e5d63cfabd14fa4b9180ca62b10f48): The IFRS crate isolates provision calculations in a separate module.

Proposed qualified behavior: Record base obligation, assumptions, dates and availability separately; prospect does not create obligation, payment or booked expense.

Revision 52 source observation at 2187ba166dcc (blob 140f822d28e5d63cfabd14fa4b9180ca62b10f48): Pure provisions calculator has no work-order execution authority.

Proposed readiness behavior: Maintenance risk/cost estimate is not incurred obligation or posting. Require rule and occurrence evidence.

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

Reconciliation rule: Retain input estimate identity and its stated evidence availability separately from rounded output representation; absent estimate must not be silently converted into known zero.

# Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/calculations/ifrs/src/provisions.rs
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

File-specific proposed acceptance (NotRun): Use mock estimates explicit zero and missing, both potentially displaying zero in a legacy format; proposed result metadata distinguishes missing source estimate and exact zero.

Proposed acceptance IDs ASR08, ASR15 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs OP08, OP11 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F0763 · rust/crates/calculations/ifrs/src/provisions.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/ifrs/src/provisions.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/ifrs/src/provisions.rs.md)

Source Git blob: 140f822d28e5d63cfabd14fa4b9180ca62b10f48. Companion SHA-256: 9db6acd0f6e3938d15aaeacf9991f9bebd9b9bef9c41e627567277eb7ec30534.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/ifrs/Cargo.toml): vimbai_ifrs. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [fn round2, L14](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/ifrs/src/provisions.rs#L14)
- [fn number, L18](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/ifrs/src/provisions.rs#L18)
- [fn string, L22](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/ifrs/src/provisions.rs#L22)

Local test declarations located: 4; not executed by this card.

### Implementation boundary

**Preserve:** Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
