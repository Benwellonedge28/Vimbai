# Flexible budgets and variance signs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

A budget moved to what was really made. Exact decimals; amounts are answered as text with two decimal places.

| Rule | Where it is tested |
| --- | --- |
| The multiplication comes before the division, so no cent is lost | `simple_flex` |
| A plan of nothing cannot be moved and says so | `simple_flex` |
| More cost is a loss and more income a gain | `prepared_flexed_directions` |
| A figure that was not sent is refused by name, since 2026-12-27; it was read as zero | `a_figure_nobody_sent_is_refused_by_name` |

Pinned source: [rust/crates/calculations/budgeting/src/flexible.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/budgeting/src/flexible.rs). Git blob `2c8b6c60ff689279c0c25478c31d9c7c0f4c74de`.

**Observed at the pin.** flex_budget, flex_multi_level, flex_variance_analysis, flexed_cost_per_unit and prepare_flexed handle activity flex and endpoint-specific cost/revenue direction.

**Implementation and preservation contract.** Preserve distinct signs and zero-denominator semantics; reject no basis where legacy rejects. No budget authority inferred.

**Acceptance and floor.** flex_budget fixture12000 and zero activity reject; multilevel5000 fixed plus4800 variable gives9800; spending−800 activity800, cost/unit zero denominator returns0.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-096-CALCULATIONS-COVERAGE.md).


## Flexible legacy behavior and qualified evidence

### Ownership

This file owns the flexible interface compatibility and its qualified result evidence in this module. The pinned source anchor is `rust/crates/calculations/budgeting/src/flexible.rs`, line 21. Preserve its existing compatibility behavior.

### Does not own

This file does not own other crates’ authoritative state, external execution or universal rollout approval.

### Invariants

Preserve pinned observable compatibility. flex_budget, flex_multi_level, flex_variance_analysis, flexed_cost_per_unit and prepare_flexed handle activity flex and endpoint-specific cost/revenue direction. Keep provenance and qualified result state explicit.

### Integration

~~~text
Scoped owner inputs and pinned module behavior
   ↓
Flexible legacy behavior and qualified evidence
   ↓
Flexible result reader and synthetic compatibility harness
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

**Proposed; NotRun.** flex_budget fixture12000 and zero activity reject; multilevel5000 fixed plus4800 variable gives9800; spending−800 activity800, cost/unit zero denominator returns0. Verify legacy compatibility separately and do not report an effect absent owner evidence.
