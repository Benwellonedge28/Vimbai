# Budget and variance models

Pinned source: [rust/crates/calculations/budgeting/src/budget.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/budgeting/src/budget.rs). Git blob `e975c9bd05bd7aefe245fb3d684641b2b3dd7460`.

**Observed at the pin.** prepare_budget derives gross profit and EBITDA; monitor_budget uses actual−budget and zero-budget percentage fallback; generate_forecast compounds the historical sum with default growth0.03 and seasonal factor1.

**Implementation and preservation contract.** Keep float math, threshold and forecast-default compatibility separate. Analysis is not authority to spend, post or determine cash.

**Acceptance and floor.** Revenue1000000 costs600000 and opex250000 gives gross400000 EBITDA150000; 1040 actual against1000 on_track,1060 attention_needed, zero budget yields zero percentage.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-096-CALCULATIONS-COVERAGE.md).


## Budget legacy behavior and qualified evidence

### Ownership

This file owns the budget interface compatibility and its qualified result evidence in this module. The pinned source anchor is `rust/crates/calculations/budgeting/src/budget.rs`, line 20. Preserve its existing compatibility behavior.

### Does not own

This file does not own other crates’ authoritative state, external execution or universal rollout approval.

### Invariants

Preserve pinned observable compatibility. prepare_budget derives gross profit and EBITDA; monitor_budget uses actual−budget and zero-budget percentage fallback; generate_forecast compounds the historical sum with default growth0.03 and seasonal factor1. Keep provenance and qualified result state explicit.

### Integration

~~~text
Scoped owner inputs and pinned module behavior
   ↓
Budget legacy behavior and qualified evidence
   ↓
Budget result reader and synthetic compatibility harness
~~~

### Scalability

No semantic limit is imposed on scoped rows. Return capacity or incomplete state rather than silently truncate.

### Determinism

Freeze input edition, identity, applicable units and deterministic ordering at the owner boundary.

### Resource safety

Use safe Rust and bounded work; preserve prior authoritative records on error, stop or unavailable dependencies.

### Errors

Distinguish missing evidence, incompatible inputs, incomplete coverage and dependency unavailable.

### Serialization

Retain the current wire shape for compatibility; keep qualification and provenance explicit and distinguish missing from verified zero.

### Testing

**Proposed; NotRun.** Revenue1000000 costs600000 and opex250000 gives gross400000 EBITDA150000; 1040 actual against1000 on_track,1060 attention_needed, zero budget yields zero percentage. Verify legacy compatibility separately and do not report an effect absent owner evidence.
