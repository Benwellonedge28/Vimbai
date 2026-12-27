# Actual cost model and favorable signs

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Addresses `actual-cost-*`. The variance is the budget less the actual cost.

| Rule | Where it is tested |
| --- | --- |
| How much, times what it cost, and the parts together | `how_much_times_what_it_cost` |
| Over, under and on the budget; no part of a budget of nothing | `over_under_and_on_the_budget` |
| The parts of a variance come to the whole | `the_parts_come_to_the_whole` |

Pinned source: [rust/crates/calculations/cost_accounting/src/actual_cost.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/cost_accounting/src/actual_cost.rs). Git blob `3b8c47bd8f12d8692f0d15c7b8b4d14e62060ba9`.

**Observed at the pin.** actual_material_cost and actual_labour_cost multiply quantity by rate; total_actual_cost sums sections; compare_actual_to_budget uses budget less actual.

**Implementation and preservation contract.** Preserve favorable sign and supplied-component categories. Actual label not independent observed consumption.

**Acceptance and floor.** 200+450+350=1000, budget1000 actual900 gives +100 and actual1100 gives −100.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).


## Actual cost legacy behavior and qualified evidence

### Ownership

This file owns the actual cost interface compatibility and its qualified result evidence in this module. The pinned source anchor is `rust/crates/calculations/cost_accounting/src/actual_cost.rs`, line 14. Preserve its existing compatibility behavior.

### Does not own

This file does not own other crates’ authoritative state, external execution or universal rollout approval.

### Invariants

Preserve pinned observable compatibility. actual_material_cost and actual_labour_cost multiply quantity by rate; total_actual_cost sums sections; compare_actual_to_budget uses budget less actual. Keep provenance and qualified result state explicit.

### Integration

~~~text
Scoped owner inputs and pinned module behavior
   ↓
Actual cost legacy behavior and qualified evidence
   ↓
Actual cost result reader and synthetic compatibility harness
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

**Proposed; NotRun.** 200+450+350=1000, budget1000 actual900 gives +100 and actual1100 gives −100. Verify legacy compatibility separately and do not report an effect absent owner evidence.
