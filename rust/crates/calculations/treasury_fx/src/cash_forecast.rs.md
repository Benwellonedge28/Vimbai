# Daily and weekly legacy cash forecast

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

A cash forecast day by day, with weeks, months and three scenarios. Address `cash-flow-forecast`.

| Rule | Where it is tested |
| --- | --- |
| A payment falls on day 1 and after each period. Monthly (30 days) and annual (365 days) payments count now | `every_payment_falls_on_the_first_day_and_after_each_period` |
| Weeks have 7 days and months 30; the last can be shorter | `weeks_and_months_are_added_up_and_the_last_can_be_shorter` |
| The good scenario is better than the bad one, in debt as well | `the_good_scenario_is_better_even_in_debt` |
| An unknown period and a forecast over a hundred years are refused | `a_payment_that_cannot_be_placed_is_refused` |

Pinned source: [rust/crates/calculations/treasury_fx/src/cash_forecast.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/treasury_fx/src/cash_forecast.rs). Git blob `036e1b2fafd6e71d4ea501a5270034539a1e8700`.

**Observed at the pin.** forecast_cash_flow includes daily/weekly (weekly day1,8 onward), rounded daily rollup, runway from starting cash over average outflow ignoring inflows.

**Implementation and preservation contract.** Keep recurrence limits and no qualified posted cash or liability calendar.

**Acceptance and floor.** Day1 versus day7/8, monthly excluded, zero burn yields None, rollup equals daily display sum.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).


## Cash forecast compatibility and qualified results

### Ownership

This file owns the source-backed compatibility requirements and scoped output semantics of cash forecast. The pinned source anchor is `rust/crates/calculations/treasury_fx/src/cash_forecast.rs`, line 18. Preserve its existing compatibility behavior.

### Does not own

This file does not own other owner state, an external provider operation, Accounting approval, or execution of an investment, purchase, settlement, posting, or filing.

### Invariants

Preserve legacy observations as distinct compatibility behavior. forecast_cash_flow includes daily/weekly (weekly day1,8 onward), rounded daily rollup, runway from starting cash over average outflow ignoring inflows. A synthetic fallback or incomplete basis must be identifiable and cannot become a qualified externally owned effect.

### Integration

~~~text
Typed synthetic cases with explicit effective cutoff and evidence version
   ↓
Cash forecast compatibility and qualified results
   ↓
Scoped cash forecast compatibility harness and independently qualified result reader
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

**Proposed; NotRun.** Pin this synthetic compatibility case: Day1 versus day7/8, monthly excluded, zero burn yields None, rollup equals daily display sum. Compare the qualified projection without applying an external effect; preserve any legacy fallback as explicitly unqualified.
