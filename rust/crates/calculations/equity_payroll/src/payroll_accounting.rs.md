# Exact payroll accounting projection

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The journal of a payroll, at `payroll-accounting-process`. Before 2026-12-26 PAYE of 25%, NSSA of 3% and pension of 5% were filled in, and the employer always
paid 7% and 3%. Now `paye_rate` (or `paye`, the amount from the tax bands), `nassa_rate` and `pension_rate` of every person, and `employer_pension_rate` and
`employer_nassa_rate`, have to be sent; 0 means none. The lines are a proposal and nothing is posted.

| Rule | Where it is tested |
| --- | --- |
| The journal is the sum of the payslips and its two sides are equal | `the_journal_is_the_sum_of_the_payslips_and_balances` |
| A missing rate is asked for by name | `a_rate_nobody_sent_is_asked_for` |
| PAYE can be an amount | `paye_can_be_the_amount_from_the_tax_bands` |
| `nassa_earnings_limit` stops NSSA for both sides | `nssa_stops_at_its_limit_for_both_sides` |
| Deductions above the pay are refused, naming the person | `a_pay_that_goes_below_nothing_is_refused_by_name` |
| Every digit is kept | `every_digit_of_a_large_salary_is_kept` |

Pinned source: [rust/crates/calculations/equity_payroll/src/payroll_accounting.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/equity_payroll/src/payroll_accounting.rs). Git blob `d6d545e24d43ccbddb3df09bdb4c23f08d69a973`.

**Observed at the pin.** process_payroll aggregates salary/deduction amounts via Common Money; modeled pension0.07 and employer NSSA0.03; JSON adapter fixed names and defaults.

**Implementation and preservation contract.** Preserve exact input and wire rounding; fixed rates are not policy and journal candidates not posted.

**Acceptance and floor.** Precision beyond float, zero-salary shell and two-employee rollup with separate employer fields.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).


## Batch 115 readiness rider: Return balanced payroll intent, not journal receipt

[Review scope](../../../../../review/BATCH-115-PAYROLL-REIMBURSEMENT-PACKET.md). Existing design and scoped repository observations reconciled in this payroll and reimbursement packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `d6d545e24d43ccbddb3df09bdb4c23f08d69a973`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Calculations proposes; Accounting interprets and Ledger Services commits

**Typed input and preconditions:** Exact gross/deductions/employer lines, account-purpose mapping, scope, RunEvidenceId and rounding; pinned uses Money and literal contribution assumptions..

**Required result:** Qualified intent includes exact role totals and no unexplained imbalances; version policy rules and keep old result separate.

**Failure/no-effect boundary:** Literal employer schedules not current regulatory facts; no Ledger commit from calculated lines.

**Acceptance cases (NotRun):**

- B115-13-A: Synthetic gross100 deductions15 employer8 yield balanced proposed totals and no recognized cash.
- B115-13-B: Any imbalance after declared rounding blocks intent without inserting a plug.


---

## Candidate 104: source-anchored implementation readiness

# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/calculations/equity_payroll/src/payroll_accounting.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/equity_payroll/src/payroll_accounting.rs). Start at the pinned review anchor **struct EmployeeSalary**, line 12; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/crates/calculations/equity_payroll/src/payroll_accounting.rs:12` (`pub struct EmployeeSalary {`): The accounting calculation defines employee salary input metadata as a separate type.

Revision 59 source observation at 2187ba166dcc (blob d6d545e24d43ccbddb3df09bdb4c23f08d69a973): Payroll accounting calculations are separated from remuneration calculation.

Proposed qualified behavior: Return candidate debits/credits and source links in exact units; do not persist or mark authorization, incurred liability or posting status.

Revision 36 source observation at 2187ba166dcc (blob d6d545e24d43ccbddb3df09bdb4c23f08d69a973): Employer pension and NSSA use literal legacy 7% and 3% of total gross; amounts are emitted as proposals.

Proposed protected behavior: Use effective approved plan rules with explicit pensionable basis and rounding for protected contributions. Historical fallback is not current policy or evidence of remittance.

Revision 19, source observation at 2187ba166dcc (Git blob d6d545e24d43ccbddb3df09bdb4c23f08d69a973): process_payroll_from_json uses compatibility default rates when fields are absent; EmployeeSalary uses exact Money for gross but rates are f64.

Proposed protected behavior: Treat draft legs as advisory. Protected calculation receives exact rate terms and effective rule references; zero and missing rates are not interchangeable. Verify person totals, employer charge and bounded rounding residual before issuing a calculation evidence record. Leave account mapping and durable journal to their owners.

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

Reconciliation rule: Retain source salary record edition and exact currency basis alongside proposed aggregation output; absent source amount is unknown rather than silently zero.

# Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/calculations/equity_payroll/src/payroll_accounting.rs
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

Protected representation: Bind calculated per-member employee and employer portions separately to payroll cut, rule revision and exact decimals.

Protected representation: Keep original input strings and represent proposed rates as exact decimal or rational with named rounding; never route Number values through binary float for a protected commit.

Preserve Common exact values, currency, basis and evidence IDs; distinguish zero, absent, invalid and withheld.

# Testing

File-specific proposed acceptance (NotRun): Mock salary records A explicitly zero and B missing amount; keep two distinct input states and mark aggregate source coverage incomplete without altering any actual record.

Proposed acceptance IDs WFX02, WFX05, WFX16 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs IP10, IP11 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs PR13, PR16 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F0741 · rust/crates/calculations/equity_payroll/src/payroll_accounting.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/equity_payroll/src/payroll_accounting.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/equity_payroll/src/payroll_accounting.rs.md)

Source Git blob: d6d545e24d43ccbddb3df09bdb4c23f08d69a973. Companion SHA-256: 5f5a3cb557514d0566d122239731eabb527bc2742152e929a8c7b2855fa70ed1.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/equity_payroll/Cargo.toml): vimbai_equity_payroll. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [struct EmployeeSalary, L12](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/equity_payroll/src/payroll_accounting.rs#L12)
- [struct JournalLine, L24](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/equity_payroll/src/payroll_accounting.rs#L24)
- [struct PayrollAccountingOutput, L31](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/equity_payroll/src/payroll_accounting.rs#L31)

Local test declarations located: 5; not executed by this card.

### Implementation boundary

**Preserve:** Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
