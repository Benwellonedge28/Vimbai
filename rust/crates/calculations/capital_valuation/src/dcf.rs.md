# Discounted cash flow primitives

Pinned source: [rust/crates/calculations/capital_valuation/src/dcf.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/capital_valuation/src/dcf.rs). Git blob `97842f6a066fa7b3e153275a953bfe039a78b484`.

**Observed at the pin.** npv discounts flows/includes positive residual/subtracts initial; npv_percent scales input; profitability_index guards denominator.

**Implementation and preservation contract.** Preserve percent versus fraction and residual guard. No confirmed fair value.

**Acceptance and floor.** Initial100 flow121 rate10 percent NPV10 PI1.1; compare decimal equivalent and negative residual excluded.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-100-CALCULATIONS-COVERAGE.md).


## Batch 103 readiness rider: Pin discount timing and fraction convention

[Review scope](../../../../../review/BATCH-103-NUMERICAL-EVIDENCE-PACKET.md). Existing design and scoped repository observations reconciled in this numerical evidence packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `97842f6a066fa7b3e153275a953bfe039a78b484`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Calculations owns NPV; Finance supplies approved scenario and timing.

**Typed input and preconditions:** Nonnegative InitialOutlay, indexed same-currency net flows, residual at final period, rate r > −1, scenario and horizon declared.

**Required result:** Compute −outlay plus sum flow at t divided by (1+r)^t and final residual discounted once. Return exact NPV and presentation separately.

**Failure/no-effect boundary:** No floating-label promotion; incorrect period order, duplicate t or invalid rate fail. Missing final horizon blocks residual valuation.

**Acceptance cases (NotRun):**

- B103-20-A: Outlay 100, year-one 110 and r=.10 returns NPV 0 exactly.
- B103-20-B: Residual 10 at year one with zero net flow and r=.25 returns 8 before outlay; never add it at t=0.
