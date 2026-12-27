# Budgeted and flexible cost estimates

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Addresses `budgeted-cost-*`.

| Rule | Where it is tested |
| --- | --- |
| A plan is its parts | `a_plan_is_its_parts` |
| `fixed_cost` does not follow the output | `fixed_costs_do_not_follow_the_output` |
| An item without an amount is named, and there is no total | `an_item_without_an_amount_gives_no_total` |
| Less output than planned is above zero in `output_variance`, and below zero in `volume_variance` | `less_output_than_planned` |
| Percentages may miss 100 by a hundredth, and the parts still come to the total | `the_parts_come_to_the_total` |

Until 2026-12-27 fields with other names were ignored, and the answer was zero.

Pinned source: [rust/crates/calculations/cost_accounting/src/budgeted_cost.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/cost_accounting/src/budgeted_cost.rs). Git blob `84636a26f031479f7c881de865fbdd1d36f4f096`.

**Observed at the pin.** create_budgeted_cost and total_budget aggregate input; flexible_budget and compare_output use opposite variance ordering; breakdown requires percentages near100.

**Implementation and preservation contract.** Retain endpoint-specific signs and tolerance, no real budget permission.

**Acceptance and floor.** 1000 to1200 at5 shows +1000 flex; compare1000 to900 at4 +400; 100.005 accepted and100.02 rejected.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).


## Budgeted cost legacy behavior and qualified evidence

### Ownership

This file owns the budgeted cost interface compatibility and its qualified result evidence in this module. The pinned source anchor is `rust/crates/calculations/cost_accounting/src/budgeted_cost.rs`, line 18. Preserve its existing compatibility behavior.

### Does not own

This file does not own other crates’ authoritative state, external execution or universal rollout approval.

### Invariants

Preserve pinned observable compatibility. create_budgeted_cost and total_budget aggregate input; flexible_budget and compare_output use opposite variance ordering; breakdown requires percentages near100. Keep provenance and qualified result state explicit.

### Integration

~~~text
Scoped owner inputs and pinned module behavior
   ↓
Budgeted cost legacy behavior and qualified evidence
   ↓
Budgeted cost result reader and synthetic compatibility harness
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

**Proposed; NotRun.** 1000 to1200 at5 shows +1000 flex; compare1000 to900 at4 +400; 100.005 accepted and100.02 rejected. Verify legacy compatibility separately and do not report an effect absent owner evidence.
