# Metric forecasting and uncertainty

Pinned source: [rust/crates/calculations/budgeting/src/forecasting.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/budgeting/src/forecasting.rs). Git blob `54d2d4e35b38306350987b5dce477c9c7f0ca8e9`.

**Observed at the pin.** forecast_metric repeats last value for short series, selects linear when R² clears threshold0.7 else smoothing alpha0.3, and reports 1.96-standard-error bands.

**Implementation and preservation contract.** Retain method labels, legacy bands and extrapolation basis; not guaranteed forecasting performance or posting.

**Acceptance and floor.** Short fixture 12,12; known linear fixture50,60 and R²1; exponential fixture36.32,46.68 with lower bounds4.08,14.44.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-096-CALCULATIONS-COVERAGE.md).


## Forecasting compatibility and qualified results

### Ownership

This file owns the source-backed compatibility requirements and scoped output semantics of forecasting. The pinned source anchor is `rust/crates/calculations/budgeting/src/forecasting.rs`, line 15. Preserve its existing compatibility behavior.

### Does not own

This file does not own other owner state, an external provider operation, Accounting approval, or execution of an investment, purchase, settlement, posting, or filing.

### Invariants

Preserve legacy observations as distinct compatibility behavior. forecast_metric repeats last value for short series, selects linear when R² clears threshold0.7 else smoothing alpha0.3, and reports 1.96-standard-error bands. A synthetic fallback or incomplete basis must be identifiable and cannot become a qualified externally owned effect.

### Integration

~~~text
Typed synthetic cases with explicit effective cutoff and evidence version
   ↓
Forecasting compatibility and qualified results
   ↓
Scoped forecasting compatibility harness and independently qualified result reader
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

**Proposed; NotRun.** Pin this synthetic compatibility case: Short fixture 12,12; known linear fixture50,60 and R²1; exponential fixture36.32,46.68 with lower bounds4.08,14.44. Compare the qualified projection without applying an external effect; preserve any legacy fallback as explicitly unqualified.
