# Current and deferred provision model

Pinned source: [rust/crates/calculations/tax_reporting/src/provision.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/tax_reporting/src/provision.rs). Git blob `f12a7c50b0287fea7911c65d7784a0e29fe51b80`.

**Observed at the pin.** Adjusts pretax basis, tracks loss utilization and zero floor, separates deferred positions and valuation allowance.

**Implementation and preservation contract.** Keep distinction between position and expense, not authoritative tax rate or posted provision.

**Acceptance and floor.** Negative pretax with positive carryforward means no current amount and no utilization; allowance changes net deferred.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).


## Batch 115 readiness rider: Preserve signed deferred reporting separate from payroll

[Review scope](../../../../../review/BATCH-115-PAYROLL-REIMBURSEMENT-PACKET.md). Existing design and scoped repository observations reconciled in this payroll and reimbursement packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `f12a7c50b0287fea7911c65d7784a0e29fe51b80`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Tax reporting calculation authority

**Typed input and preconditions:** Basis revision, exact temporary differences, method and stated sign convention; pinned uses floating fields and distinct net/deferred allowance semantics..

**Required result:** Produce candidate with exact disclosed sign and single rounding policy under supported qualified mode.

**Failure/no-effect boundary:** No promotion to payroll liability, remittance or posted journal from model output.

**Acceptance cases (NotRun):**

- B115-18-A: Deductible difference case produces expected negative modeled deferred expense under stated test method.
- B115-18-B: Unknown policy or basis withholds qualified result and preserves historic model display.
