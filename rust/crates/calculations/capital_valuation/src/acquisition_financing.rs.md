# Financing structure compatibility

Pinned source: [rust/crates/calculations/capital_valuation/src/acquisition_financing.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/capital_valuation/src/acquisition_financing.rs). Git blob `d2b86dd9c860beb4e11647f337c179a63d9a5203`.

**Observed at the pin.** structure models 60/25/15 debt with base-rate margins 0/3/6 points; financing_options mixes fractional WACC for low/high with percent for chosen.

**Implementation and preservation contract.** Preserve per-field units in old API; explicit separate version to normalize units. No actual funding or legal terms.

**Acceptance and floor.** Debt100 apportions60/25/15; assert differing units and zero-deal guards.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-100-CALCULATIONS-COVERAGE.md).


## Batch 103 readiness rider: Separate tranche percentages and basis

[Review scope](../../../../../review/BATCH-103-NUMERICAL-EVIDENCE-PACKET.md). Existing design and scoped repository observations reconciled in this numerical evidence packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `d2b86dd9c860beb4e11647f337c179a63d9a5203`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Calculations owns hypothetical capital stack, never credit approval.

**Typed input and preconditions:** Exact deal amount, debt/equity slices with stable TrancheIds, AmountBasis, cost fraction and approved scenario.

**Required result:** Require sum of debt slices and equity to equal total deal; any displayed funding percentage equals amount over declared basis. Distinguish debt suballocation from whole-deal share.

**Failure/no-effect boundary:** Legacy 15% equity display and residual actual equity are separate compatibility observations, not qualified stack. Missing amounts are not zero.

**Acceptance cases (NotRun):**

- B103-28-A: Deal 10m split debt 4m and equity 6m yields 40% and 60% on deal basis.
- B103-28-B: An equity row labeled 15% on deal basis but amount 6m is rejected for mismatch before producing advice.
