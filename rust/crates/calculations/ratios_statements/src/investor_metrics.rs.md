# Investor metrics and benchmarks

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Addresses `du-pont`, `asset-turnover`, `croic`, `eva` and `eps`.

| Rule | Where it is tested |
| --- | --- |
| The return on the equity as three factors and as five | `the_return_on_the_equity_taken_apart` |
| A factor of nothing is null, and so is what needs it | `a_factor_of_nothing_is_no_factor` |
| How hard the assets work; an industry is only compared with when its figures are sent | `how_hard_the_assets_work` |
| Each earlier year has the return of its own figures in `history`, and the average is of up to five years | `an_earlier_year_returns_what_it_returned` |
| A year without figures has no return and is named | `a_year_without_figures_has_no_return` |
| What is made above the cost of capital; `segment_shares` and `previous_eva` come from the caller | `what_is_made_above_the_cost_of_capital` |
| Parts that do not come to one, no capital, or a rate above 1 are refused | `capital_and_parts_that_cannot_be_right_are_refused` |
| Options make the profit for each share smaller | `options_make_the_profit_for_each_share_smaller` |
| What would raise it is left out: a loss is never made smaller | `what_would_raise_the_profit_for_each_share_is_left_out` |

Until 2026-12-26 every earlier year returned nine tenths of this one, whatever the company had sent.

Pinned source: [rust/crates/calculations/ratios_statements/src/investor_metrics.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/ratios_statements/src/investor_metrics.rs). Git blob `7edd4b40e7dba4c42ad07faede36e418d2cdac81`.

**Observed at the pin.** DuPont three/five factors, turnover cycle using365 days and post-combination integer cast; CROIC uses exact-number operations and fixed benchmark; EVA/EPS also provided.

**Implementation and preservation contract.** Keep guard and precision per output. Separate synthetic history from observed markets and modeled benchmark from advice.

**Acceptance and floor.** Zero assets turnover0; fractional DSO/DIO/DPO combined then cast; CROIC exactly .12 and above.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-100-CALCULATIONS-COVERAGE.md).


## Batch 103 readiness rider: Version day-count and comparisons

[Review scope](../../../../../review/BATCH-103-NUMERICAL-EVIDENCE-PACKET.md). Existing design and scoped repository observations reconciled in this numerical evidence packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `7edd4b40e7dba4c42ad07faede36e418d2cdac81`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Calculations evaluates indicators only.

**Typed input and preconditions:** ScopedFinancialFacts, MetricId, DayCountBasis, optional BenchmarkRevision and DisplayScale.

**Required result:** Use declared basis in exact ratios and compare exact ratio before display rounding. Benchmarks need same metric, basis and scope.

**Failure/no-effect boundary:** Reject expired or incompatible benchmark for assessment while keeping independently qualified ratio; nonfinite legacy float cannot enter.

**Acceptance cases (NotRun):**

- B103-15-A: NetCreditSales 3600 and AverageReceivables 100 give 10 days on 360-day basis versus 365/36 on 365.
- B103-15-B: Exact 0.12001 exceeds an applicable strict 0.12 threshold even if both display 12.00%.


## Investor metrics compatibility and qualified results

### Ownership

This file owns the source-backed compatibility requirements and scoped output semantics of investor metrics. The pinned source anchor is `rust/crates/calculations/ratios_statements/src/investor_metrics.rs`, line 18. Preserve its existing compatibility behavior.

### Does not own

This file does not own other owner state, an external provider operation, Accounting approval, or execution of an investment, purchase, settlement, posting, or filing.

### Invariants

Preserve legacy observations as distinct compatibility behavior. DuPont three/five factors, turnover cycle using365 days and post-combination integer cast; CROIC uses exact-number operations and fixed benchmark; EVA/EPS also provided. A synthetic fallback or incomplete basis must be identifiable and cannot become a qualified externally owned effect.

### Integration

~~~text
Typed synthetic cases with explicit effective cutoff and evidence version
   ↓
Investor metrics compatibility and qualified results
   ↓
Scoped investor metrics compatibility harness and independently qualified result reader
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

**Proposed; NotRun.** Pin this synthetic compatibility case: Zero assets turnover0; fractional DSO/DIO/DPO combined then cast; CROIC exactly .12 and above. Compare the qualified projection without applying an external effect; preserve any legacy fallback as explicitly unqualified.
