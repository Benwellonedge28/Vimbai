# Dynamic ratios, peer and trend shapes

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Addresses `ratio-analysis-ratios`, `ratio-analysis-peer-comparison` and `ratio-analysis-trend`. This is the only copy: `ratios.rs` was a second one.

| Rule | Where it is tested |
| --- | --- |
| The ratios of a whole company, and a score made of four of them | `every_ratio_of_a_whole_company` |
| A market value, an interest or a profit before interest that was not sent is named and never made up | `nothing_stands_in_for_a_market_value_or_a_profit_that_was_not_sent` |
| Nothing is divided by zero: there is no ratio then | `a_company_without_interest_profit_or_equity_has_no_ratio_to_them` |
| Every digit is kept, and an unreadable figure is refused | `a_long_amount_keeps_its_digits_and_an_unreadable_one_is_refused` |
| Limits are compared before rounding | `the_limits_are_met_by_the_figure_and_not_by_what_is_shown` |
| A year has 365 days unless `days_in_year` says otherwise | `a_year_can_have_360_days` |
| Among others, less debt is better; a company without a figure is left out; the average is that of the others | `a_place_among_others` |
| A forecast goes on by the average step | `a_trend_goes_on_the_way_it_went` |

Until 2026-12-26 a company that sent no market value was worth three times its equity. The app does not know the market value of a business, so it now shows no price to earnings.

Pinned source: [rust/crates/calculations/ratios_statements/src/ratio_analysis.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/ratios_statements/src/ratio_analysis.rs). Git blob `559627fd846597c894e236bd6f75881e66e4404e`.

**Observed at the pin.** ratios, peer_comparison and trend return JSON; equity defaults market cap×3, EBIT net income, interest1, ROCE guarded; working capital Money string.

**Implementation and preservation contract.** Preserve dynamic defaults and wire differences; modeled peer/market metrics not live market evidence.

**Acceptance and floor.** Pinned current1.5 ROCE17.14 working capital string1000000 PE15 score47.33; one .9 quick-ratio point stable with no prediction.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-100-CALCULATIONS-COVERAGE.md).


## Ratio analysis compatibility and qualified results

### Ownership

This file owns the source-backed compatibility requirements and scoped output semantics of ratio analysis. The pinned source anchor is `rust/crates/calculations/ratios_statements/src/ratio_analysis.rs`, line 16. Preserve its existing compatibility behavior.

### Does not own

This file does not own other owner state, an external provider operation, Accounting approval, or execution of an investment, purchase, settlement, posting, or filing.

### Invariants

Preserve legacy observations as distinct compatibility behavior. ratios, peer_comparison and trend return JSON; equity defaults market cap×3, EBIT net income, interest1, ROCE guarded; working capital Money string. A synthetic fallback or incomplete basis must be identifiable and cannot become a qualified externally owned effect.

### Integration

~~~text
Typed synthetic cases with explicit effective cutoff and evidence version
   ↓
Ratio analysis compatibility and qualified results
   ↓
Scoped ratio analysis compatibility harness and independently qualified result reader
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

**Proposed; NotRun.** Pin this synthetic compatibility case: Pinned current1.5 ROCE17.14 working capital string1000000 PE15 score47.33; one .9 quick-ratio point stable with no prediction. Compare the qualified projection without applying an external effect; preserve any legacy fallback as explicitly unqualified.
