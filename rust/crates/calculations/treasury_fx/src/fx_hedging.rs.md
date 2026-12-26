# FX exposures and hedge models

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

What an amount in another currency can lose, and what covering it costs. Both calculations are in exact decimals. The second, `analyze_currency_hedge`, has the address `currency-hedging-analyze`.

| Rule | Where it is tested |
| --- | --- |
| The possible loss is an amount. Until 2026-12-26 it was 100 times too large | `fx_hedge_reports_the_loss_as_an_amount` |
| The rate of today has to be sent; without a forward rate there is no loss | `fx_hedge_defaults_forward_to_spot_and_needs_a_spot_rate` |
| What is at risk in each currency and in all of them, as if they fell together | `what_is_at_risk_in_each_currency` |
| A hedge that is too large is sold; until 2026-12-26 nothing was said about it | `a_hedge_is_made_larger_or_smaller_to_reach_the_target` |
| An exposure without its rate is refused | `a_large_open_risk_is_named_and_an_exposure_needs_its_rate` |

Open, for the owner: a hedge costs a tenth of the swing of a year, whatever the instrument.

Pinned source: [rust/crates/calculations/treasury_fx/src/fx_hedging.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/treasury_fx/src/fx_hedging.rs). Git blob `ea6176bfd54c4f609e609d01337ae084e74444be`.

**Observed at the pin.** calculate_fx_hedge uses amount times ratio and fixed .002 charge; analyze_currency_hedge uses fixed conversions and VaR multiplier1.65.

**Implementation and preservation contract.** Preserve scale/placeholder distinctions and no real trading, quote, posting or risk approval.

**Acceptance and floor.** Ratio0/1, known/absent currencies and modeled status branch.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).


## Calculate fx hedge compatibility boundary

### Ownership

This file owns calculate fx hedge existing compatibility contract and its new synthetic qualification boundary. Retain the compatibility behavior at pinned source line 71.

### Does not own

This file does not own owner mutations, production work, or qualification of missing records.

### Invariants

Preserve the pinned calculate fx hedge behavior and existing return shape. Treat an observed result, an unavailable source and an unqualified partial result as distinct; compatibility does not supply missing owner evidence.

### Integration

~~~text
Exact pinned synthetic scope, cutoff and local test input
   ↓
Calculate fx hedge compatibility boundary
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

**Proposed; NotRun.** Retain original calculate fx hedge scenario; retry the same mock read under the same explicit edition and compare observed identity. With the original independent source unavailable, do not promote compatibility output to qualified evidence.
