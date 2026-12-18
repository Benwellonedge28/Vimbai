# Legacy payroll run and fixed taxes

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
