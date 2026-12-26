# Legacy payroll run and fixed taxes

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

What is taken from pay and what the employer pays on top, at the rates the caller sends. Before 2026-12-26 four American taxes came off everyone's pay, and a
person without a pay was paid 5,000. Both addresses, `payroll-run` and `payroll-taxes`, are new; the app has no screen for them. Exact decimals, answered as
text with two decimal places. The answer says `calculated`, not `processed`: nobody was paid by it.

| Rule | Where it is tested |
| --- | --- |
| Pay less taxes less deductions, for each person and in total | `a_run_takes_off_what_was_sent_and_adds_up` |
| No rate and no pay is filled in; an empty list means no taxes | `no_rate_and_no_pay_is_filled_in` |
| Above its limit a tax takes nothing more, counting what was paid earlier | `a_limit_stops_the_charge_and_counts_earlier_pay` |
| The employee's and the employer's part are kept apart | `what_the_employee_and_the_employer_pay_are_kept_apart` |
| Pay below nothing, a rate above 1, and a tax named twice are refused | `a_run_that_cannot_be_right_is_refused` |
| Every digit is kept | `every_digit_of_a_large_pay_is_kept` |

Pinned source: [rust/crates/calculations/equity_payroll/src/payroll.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/equity_payroll/src/payroll.rs). Git blob `9c80b30ccca479ab818661eab7b1b9c3c0eded20`.

**Observed at the pin.** payroll_run aggregates floating gross/deductions/tax; payroll_taxes uses fixed rates and contribution caps.

**Implementation and preservation contract.** Maintain compatibility values as historical calculator inputs, not current law or payout authority.

**Acceptance and floor.** Vary wages across both cap boundaries and compare absent versus explicit gross.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).


## Batch 115 readiness rider: Separate payroll estimate and qualified run computation

[Review scope](../../../../../review/BATCH-115-PAYROLL-REIMBURSEMENT-PACKET.md). Existing design and scoped repository observations reconciled in this payroll and reimbursement packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `9c80b30ccca479ab818661eab7b1b9c3c0eded20`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Calculations owns formula, Payroll and policy owner supply evidence

**Typed input and preconditions:** Exact input lines, scoped EarningsCut, PolicyRevision and rounding trace; pinned floating compatibility path uses defaults, rounding and literal taxes/rates..

**Required result:** Retain compatibility result labeled legacy; proposed qualified pure outcome uses supplied verified policy and exact eligible inputs.

**Failure/no-effect boundary:** Processed flag or omitted-gross fallback cannot authorize pay or remittance.

**Acceptance cases (NotRun):**

- B115-12-A: Absent gross remains a compatibility default only; protected result MissingInput.
- B115-12-B: Distinct approved synthetic policy versions yield independently reproducible candidate revisions, not rewritten historic runs.


---

## Candidate 104: source-anchored implementation readiness

# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/calculations/equity_payroll/src/payroll.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/equity_payroll/src/payroll.rs). Start at the pinned review anchor **struct EmployeeInput**, line 7; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/crates/calculations/equity_payroll/src/payroll.rs:7` (`pub struct EmployeeInput {`): The module defines a typed employee input record separately from payroll calculation output.

Revision 59 source observation at 2187ba166dcc (blob 9c80b30ccca479ab818661eab7b1b9c3c0eded20): The pure crate has a standalone payroll module.

Proposed qualified behavior: Separate employee-pay and employer-cost fields, exact rates and timing; absent rule or unit is an unknown calculation basis, not zero.

Revision 19, source observation at 2187ba166dcc (Git blob 9c80b30ccca479ab818661eab7b1b9c3c0eded20): payroll_run uses fixed rates and f64, and payroll_taxes includes hardcoded caps. Neither is verified effective policy.

Proposed protected behavior: Keep existing examples and compatibility behavior addressable. Qualified callers must supply exact monetary inputs and versioned approved rule outputs, not use fixed examples as fallback. Allocate rounding explicitly at the prescribed employee or employer cut; reconcile declared aggregate to the exact sum of recognized lines.

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

Reconciliation rule: Preserve each input record's source identity and reporting period independent of displayed employee label and derived total; calculation does not establish payroll execution.

# Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/calculations/equity_payroll/src/payroll.rs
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

Encode versioned worker and employment identity, exact units and effective cut, and keep observed, calculated and posted states distinguishable.

Protected representation: Label legacy outputs as estimates; preserve policy digest, precise source values and rounding mode on the protected path.

Preserve Common exact values, currency, basis and evidence IDs; distinguish zero, absent, invalid and withheld.

# Testing

File-specific proposed acceptance (NotRun): Provide two mock employee input references with same label and hours but different IDs; outputs retain separate input identities and no payment or posting evidence.

Proposed acceptance IDs WFX10, WFX11, WFX16 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs PR13, PR16 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F0740 · rust/crates/calculations/equity_payroll/src/payroll.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/equity_payroll/src/payroll.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/equity_payroll/src/payroll.rs.md)

Source Git blob: 9c80b30ccca479ab818661eab7b1b9c3c0eded20. Companion SHA-256: e5132d0fe649a4b13cd527b7fc8099ca8c285c168360e65f8ef86e3339f954cb.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/equity_payroll/Cargo.toml): vimbai_equity_payroll. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [struct EmployeeInput, L7](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/equity_payroll/src/payroll.rs#L7)
- [fn default_gross, L13](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/equity_payroll/src/payroll.rs#L13)
- [struct EmployeePay, L18](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/equity_payroll/src/payroll.rs#L18)

Local test declarations located: 4; not executed by this card.

### Implementation boundary

**Preserve:** Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
