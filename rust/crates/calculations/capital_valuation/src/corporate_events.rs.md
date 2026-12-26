# Corporate event models

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Addresses `deal-structuring-structure`, `post-merger-track` and `synergy-analysis-analyze`. The disposal moved on 2026-12-26 to `vimbai_group_accounting::divestiture`, which has the same sum in exact decimals and the address `divestiture`. No address used the one here.

| Rule | Where it is tested |
| --- | --- |
| Three ways to pay | `three_ways_to_pay` |
| The seller chooses the way, and the tax its own | `the_seller_and_the_tax_choose` |
| The parts come to the price | `the_parts_come_to_the_price` |
| Gains, costs and milestones against the plan | `a_joining_that_runs_late_and_over_budget` |
| Without a target or a budget there is no mark | `a_joining_that_goes_well_and_one_without_a_plan` |
| The worth of gains that come in different months | `what_the_gains_are_worth` |
| `irr` is the real rate for a year; the old figure is `three_year_growth` | `the_return_is_the_rate_that_makes_both_sides_equal` |
| A weak case is said to be one | `a_weak_case_is_said_to_be_one` |

Pinned source: [rust/crates/calculations/capital_valuation/src/corporate_events.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/capital_valuation/src/corporate_events.rs). Git blob `8c7ccf52637140b199fbe76b2c7dfa2b6826c558`.

**Observed at the pin.** Uses fixed deal mixes and post-merger bands; synergy discounts months/12 and adds10 percent integration cost; modeled IRR is CAGR; divestiture adds retained value to gain.

**Implementation and preservation contract.** Preserve heuristics and text; no actual terms, sale, journal or approval.

**Acceptance and floor.** Hybrid100 yields60/20/20; zero integration denominator branch and varying retained value.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-100-CALCULATIONS-COVERAGE.md).


## Calculate disposal compatibility boundary

### Ownership

This file owns calculate disposal existing compatibility contract and its new synthetic qualification boundary. Retain the compatibility behavior at pinned source line 258.

### Does not own

This file does not own owner mutations, production work, or qualification of missing records.

### Invariants

Preserve the pinned calculate disposal behavior and existing return shape. Treat an observed result, an unavailable source and an unqualified partial result as distinct; compatibility does not supply missing owner evidence.

### Integration

~~~text
Exact pinned synthetic scope, cutoff and local test input
   ↓
Calculate disposal compatibility boundary
   ↓
Compatibility reader and independent outcome check
~~~

### Scalability

Page bounded fixture data without inventing a semantic domain cap.

### Determinism

Freeze request scope and edition; preserve source ordering during comparisons.

### Resource safety

Use local fixtures and bounded work, with zero external effects.

### Errors

Keep unsupported scope, missing evidence, incomplete coverage and refused input distinct.

### Serialization

Retain pinned response shape and preserve numeric and identity provenance separately.

### Testing

**Proposed; NotRun.** Retain original calculate disposal scenario; retry the same mock read under the same explicit edition and compare observed identity. With the original independent source unavailable, do not promote compatibility output to qualified evidence.
