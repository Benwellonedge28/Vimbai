# Exact payroll accounting projection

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
