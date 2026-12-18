# Statutory-style corporate model

Pinned source: [rust/crates/calculations/tax/src/statutory.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/tax/src/statutory.rs). Git blob `e13f5ab82cd6d16ce6de5c32487cd0af6ac7e82d`.

**Observed at the pin.** Applies caller flat rate to adjusted profit, nets credit and divides liability into four modeled installments; effective rate is net liability over accounting profit.

**Implementation and preservation contract.** Retain gross/net and zero guard. Installment estimate is not approved payment or authoritative policy.

**Acceptance and floor.** Credits reduce output and effective rate; zero profit and excessive deductions fixture separately.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).


## Batch 115 readiness rider: Do not reuse corporate tax model as withholding policy

[Review scope](../../../../../review/BATCH-115-PAYROLL-REIMBURSEMENT-PACKET.md). Existing design and scoped repository observations reconciled in this payroll and reimbursement packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `e13f5ab82cd6d16ce6de5c32487cd0af6ac7e82d`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Tax formula owner and rule registry

**Typed input and preconditions:** Qualified RuleRevision, ReportingCut and exact profit/credits; pinned corporate flat model and effective-rate guard..

**Required result:** Keep model and its context labeled; payroll deductions select independently authorized rules matching purpose.

**Failure/no-effect boundary:** No installment estimates authorize scheduled payment or represent current withholding law.

**Acceptance cases (NotRun):**

- B115-16-A: Zero profit preserves legacy rate-display behavior, separate from evidence status.
- B115-16-B: Payroll policy request must not dispatch to corporate calculator merely because numbers fit.
