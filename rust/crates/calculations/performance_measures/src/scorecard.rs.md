# Weighted scorecard parity

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Marks for how well targets were met, in four areas. Exact decimals; scores and percentages are answered as text with one decimal place.

| Rule | Where it is tested |
| --- | --- |
| Meeting a target counts 100% at most, and each target counts by its weight | `a_scorecard_scores_every_area_out_of_a_hundred` |
| A score below 70 warns. Until 2026-12-26 scores were 100 times too large, so it almost never did | `a_low_score_warns_and_an_area_without_targets_does_not_count` |
| The overall score is the mean of the areas that have targets | `a_low_score_warns_and_an_area_without_targets_does_not_count` |

Pinned source: [rust/crates/calculations/performance_measures/src/scorecard.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/performance_measures/src/scorecard.rs). Git blob `1a83ac6e95fa8fc4e3ff82cc07ee6b0dd9cf5d07`.

**Observed at the pin.** score has four fixed perspectives, unknown bucket defaults financial, weighted score legacy scaling, overall divided by four, action trigger below80 achievement and warning below70 overall.

**Implementation and preservation contract.** Preserve wire rounding and documented scale behavior for old interface. Corrected scale or qualified governance metrics require explicit version and coverage.

**Acceptance and floor.** Empty perspective and zero weight stay visible; 79 vs 80 boundary, unknown perspective and existing scale-error fixture remain distinguishable.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-096-CALCULATIONS-COVERAGE.md).


## Scorecard compatibility and qualified results

### Ownership

This file owns the source-backed compatibility requirements and scoped output semantics of scorecard. The pinned source anchor is `rust/crates/calculations/performance_measures/src/scorecard.rs`, line 11. Preserve its existing compatibility behavior.

### Does not own

This file does not own other owner state, an external provider operation, Accounting approval, or execution of an investment, purchase, settlement, posting, or filing.

### Invariants

Preserve legacy observations as distinct compatibility behavior. score has four fixed perspectives, unknown bucket defaults financial, weighted score legacy scaling, overall divided by four, action trigger below80 achievement and warning below70 overall. A synthetic fallback or incomplete basis must be identifiable and cannot become a qualified externally owned effect.

### Integration

~~~text
Typed synthetic cases with explicit effective cutoff and evidence version
   ↓
Scorecard compatibility and qualified results
   ↓
Scoped scorecard compatibility harness and independently qualified result reader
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

**Proposed; NotRun.** Pin this synthetic compatibility case: Empty perspective and zero weight stay visible; 79 vs 80 boundary, unknown perspective and existing scale-error fixture remain distinguishable. Compare the qualified projection without applying an external effect; preserve any legacy fallback as explicitly unqualified.
