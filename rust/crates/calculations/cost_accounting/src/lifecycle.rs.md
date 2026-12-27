# Lifecycle cost models

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Addresses `lifecycle-cost-calculate` and `lifecycle-cost-compare`, new on 2026-12-27.

| Rule | Where it is tested |
| --- | --- |
| Money later costs less today, and the yearly amount is worth the same | `money_later_costs_less_today` |
| Without a rate only the total is known | `without_a_rate_only_the_total_is_known` |
| The cheapest is the one that costs the least each year | `what_lasts_longer_can_be_cheaper` |
| Something without years has no cost a year | `something_that_lasts_no_time_has_no_cost_a_year` |

A one-time cost is paid when its phase begins, a yearly one at the end of each year. Until 2026-12-27 the rate was read and not used.

Pinned source: [rust/crates/calculations/cost_accounting/src/lifecycle.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/cost_accounting/src/lifecycle.rs). Git blob `5964de9d0cbf8dfd5ccf96d421128e54e74455de`.

**Observed at the pin.** create_model accumulates phase costs and duration; nonpositive duration guarded; compare_models selects valid indices and finds lowest supplied cost.

**Implementation and preservation contract.** Maintain filtering and domain guard; discount input alone not verified discounted valuation or approval.

**Acceptance and floor.** Empty phases, zero duration, two models and out-of-range compared indices.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).


## Lifecycle legacy behavior and qualified evidence

### Ownership

This file owns the lifecycle interface compatibility and its qualified result evidence in this module. The pinned source anchor is `rust/crates/calculations/cost_accounting/src/lifecycle.rs`, line 34. Preserve its existing compatibility behavior.

### Does not own

This file does not own other crates’ authoritative state, external execution or universal rollout approval.

### Invariants

Preserve pinned observable compatibility. create_model accumulates phase costs and duration; nonpositive duration guarded; compare_models selects valid indices and finds lowest supplied cost. Keep provenance and qualified result state explicit.

### Integration

~~~text
Scoped owner inputs and pinned module behavior
   ↓
Lifecycle legacy behavior and qualified evidence
   ↓
Lifecycle result reader and synthetic compatibility harness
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

**Proposed; NotRun.** Empty phases, zero duration, two models and out-of-range compared indices. Verify legacy compatibility separately and do not report an effect absent owner evidence.
