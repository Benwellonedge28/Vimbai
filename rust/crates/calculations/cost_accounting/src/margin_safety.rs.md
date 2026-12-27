# Margin-of-safety models

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Addresses `margin-of-safety`, `margin-of-safety-from-data` and `margin-of-safety-target-sales`; the last two are new on 2026-12-27.

| Rule | Where it is tested |
| --- | --- |
| How far sales can fall; low risk from 20 hundredths, medium from 10 | `how_far_sales_can_fall` |
| Without sales there is no margin and no risk is named | `without_sales_there_is_no_margin` |
| The point without a loss, from the price and the costs | `the_point_without_a_loss_from_price_and_costs` |
| What is sold for no more than it costs has no such point, and is a high risk | `what_is_sold_below_its_cost_is_a_high_risk` |
| The sales for a margin; one of 100 hundredths is refused | `the_sales_for_a_margin` |

Pinned source: [rust/crates/calculations/cost_accounting/src/margin_safety.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/cost_accounting/src/margin_safety.rs). Git blob `f37e4ee41b2bfecb0de6d326f8566f9f7f10e507`.

**Observed at the pin.** margin_of_safety subtracts break-even amounts guarding nonpositive denominators; margin_from_basic_data derives break-even from positive contribution; sales_for_target_mos returns infinity at targets100% or more.

**Implementation and preservation contract.** Preserve inclusive risk thresholds and existing numeric surface; define nonfinite wire handling independently and never report modeled sales as actual.

**Acceptance and floor.** Current100 vs break-even80 low, vs90 medium; nonpositive contribution fallback and target100 infinity on numeric interface.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).


## Margin safety legacy behavior and qualified evidence

### Ownership

This file owns the margin safety interface compatibility and its qualified result evidence in this module. The pinned source anchor is `rust/crates/calculations/cost_accounting/src/margin_safety.rs`, line 37. Preserve its existing compatibility behavior.

### Does not own

This file does not own other crates’ authoritative state, external execution or universal rollout approval.

### Invariants

Preserve pinned observable compatibility. margin_of_safety subtracts break-even amounts guarding nonpositive denominators; margin_from_basic_data derives break-even from positive contribution; sales_for_target_mos returns infinity at targets100% or more. Keep provenance and qualified result state explicit.

### Integration

~~~text
Scoped owner inputs and pinned module behavior
   ↓
Margin safety legacy behavior and qualified evidence
   ↓
Margin safety result reader and synthetic compatibility harness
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

**Proposed; NotRun.** Current100 vs break-even80 low, vs90 medium; nonpositive contribution fallback and target100 infinity on numeric interface. Verify legacy compatibility separately and do not report an effect absent owner evidence.
