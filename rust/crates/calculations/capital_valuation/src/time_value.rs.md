# Time-value compatibility helpers

Pinned source: [rust/crates/calculations/capital_valuation/src/time_value.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/capital_valuation/src/time_value.rs). Git blob `45ad924c662634ea064c4b3102ac3a0a55bbdf7b`.

**Observed at the pin.** Provides compounding PV/FV and annuity, loan and perpetuity; unknown compounding falls back annually; invalid perpetuities return bare error maps; residual appended in final year.

**Implementation and preservation contract.** Preserve units and shared two/six digit rounding, no loan or payment authority.

**Acceptance and floor.** Unknown compounding same as annual; zero rate or growth at rate yields error-only; final residual same year.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-100-CALCULATIONS-COVERAGE.md).


## Batch 103 readiness rider: Require explicit compounding and cash timing

[Review scope](../../../../../review/BATCH-103-NUMERICAL-EVIDENCE-PACKET.md). Existing design and scoped repository observations reconciled in this numerical evidence packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `45ad924c662634ea064c4b3102ac3a0a55bbdf7b`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Calculations owns exact time value methods, not loan terms.

**Typed input and preconditions:** Exact Principal, nominal fractional annual rate, declared periods per year m >0, n nonnegative whole periods, timing and method ID.

**Required result:** For compound future value use P × (1+r/m)^n with positive factor; qualified ordinary annuity pays at period end. Growing perpetuity requires r>g and amounts at next period.

**Failure/no-effect boundary:** Unsupported compounding name fails on qualified route; no annual fallback or substitute for nonpositive perpetuity spread.

**Acceptance cases (NotRun):**

- B103-23-A: 100 at 10% nominal compounded twice in one year yields 110.25.
- B103-23-B: Explicit r=g=.04 produces UndefinedPerpetuity, not 0 or infinity.
