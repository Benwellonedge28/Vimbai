# Treasury dashboard model

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The first figures of a treasurer. Address `treasury-analytics`, and the `treasury` service, which stores them.

| Rule | Where it is tested |
| --- | --- |
| How long the cash lasts, the debt that is due soon, the yield, the currency score and how much is invested | `the_first_figures_of_a_treasurer` |
| The yield needs `investment_income`; it was 5% for everybody. A figure nobody can work out is null and `unknown` | `a_figure_nobody_can_work_out_is_unknown` |
| Owing in another currency is a risk as well | `owing_in_another_currency_is_a_risk_as_well` |
| Very large amounts keep their ratios | `very_large_amounts_keep_their_ratios` |

Pinned source: [rust/crates/calculations/treasury_fx/src/analytics.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/treasury_fx/src/analytics.rs). Git blob `11b1494f27ce809ada9501f0bf6e975aadfbb163`.

**Observed at the pin.** analyze_treasury uses Common Money, ratio scale10, runway fallback999, assumed yield .05 and FX score capped100.

**Implementation and preservation contract.** Preserve decimal math and label assumptions separately from measured data or financial authority.

**Acceptance and floor.** No-outflow sentinel, FX score cap, and decimal1.75 retention.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).


## Analytics compatibility and qualified results

### Ownership

This file owns the source-backed compatibility requirements and scoped output semantics of analytics. The pinned source anchor is `rust/crates/calculations/treasury_fx/src/analytics.rs`, line 12. Preserve its existing compatibility behavior.

### Does not own

This file does not own other owner state, an external provider operation, Accounting approval, or execution of an investment, purchase, settlement, posting, or filing.

### Invariants

Preserve legacy observations as distinct compatibility behavior. analyze_treasury uses Common Money, ratio scale10, runway fallback999, assumed yield .05 and FX score capped100. A synthetic fallback or incomplete basis must be identifiable and cannot become a qualified externally owned effect.

### Integration

~~~text
Typed synthetic cases with explicit effective cutoff and evidence version
   ↓
Analytics compatibility and qualified results
   ↓
Scoped analytics compatibility harness and independently qualified result reader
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

**Proposed; NotRun.** Pin this synthetic compatibility case: No-outflow sentinel, FX score cap, and decimal1.75 retention. Compare the qualified projection without applying an external effect; preserve any legacy fallback as explicitly unqualified.
