# Time-value compatibility helpers

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Addresses `time-value-` and `future-value`, `present-value`, `simple-interest`, `effective-rate`, `annuity`, `loan-repayment`, `cash-flows` or `perpetuity`, new on 2026-12-26. The other files of this crate discount with it.

| Rule | Where it is tested |
| --- | --- |
| An amount grows and comes back; an unknown way to add interest is refused | `an_amount_grows_and_comes_back` |
| Every digit over the years | `a_long_amount_keeps_its_cents_over_the_years` |
| At most 1,200 whole periods, and a rate above -1 | `a_time_or_a_rate_that_cannot_be_counted_is_refused` |
| A long rate over all of them ends | `a_long_rate_over_a_hundred_years_of_months_ends` |
| Simple interest and the rate for a whole year | `interest_without_interest_and_a_rate_for_a_whole_year` |
| The same amount every year, and a loan | `the_same_amount_every_year` |
| Flows that differ, and flows without an end | `flows_that_differ_and_flows_without_an_end` |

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


## Time value compatibility and qualified results

### Ownership

This file owns the source-backed compatibility requirements and scoped output semantics of time value. The pinned source anchor is `rust/crates/calculations/capital_valuation/src/time_value.rs`, line 24. Preserve its existing compatibility behavior.

### Does not own

This file does not own other owner state, an external provider operation, Accounting approval, or execution of an investment, purchase, settlement, posting, or filing.

### Invariants

Preserve legacy observations as distinct compatibility behavior. Provides compounding PV/FV and annuity, loan and perpetuity; unknown compounding falls back annually; invalid perpetuities return bare error maps; residual appended in final year. A synthetic fallback or incomplete basis must be identifiable and cannot become a qualified externally owned effect.

### Integration

~~~text
Typed synthetic cases with explicit effective cutoff and evidence version
   ↓
Time value compatibility and qualified results
   ↓
Scoped time value compatibility harness and independently qualified result reader
~~~

### Scalability

No semantic limit is imposed on valid inputs. Process exact values according to an explicit work budget; surface incomplete scope without hiding rows.

### Determinism

Use versioned input, exact units, deterministic ordering and an explicit legacy-versus-qualified policy. Use the caller-supplied cutoff and preserve exact decimals.

### Resource safety

Use safe Rust and bounded memory. Run only synthetic compatibility fixtures; do not dispatch external orders or modify independently owned records.

### Errors

Keep absent basis, unsupported unit, qualified exact zero and source unavailability distinct; retain the original compatibility outcome.

### Serialization

Keep the existing supported wire shape; qualify scope, owner provenance and exact units independently from the legacy projection.

### Testing

**Proposed; NotRun.** Pin this synthetic compatibility case: Unknown compounding same as annual; zero rate or growth at rate yields error-only; final residual same year. Compare the qualified projection without applying an external effect; preserve any legacy fallback as explicitly unqualified.
