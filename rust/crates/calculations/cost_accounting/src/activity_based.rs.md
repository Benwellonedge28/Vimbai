# Activity-based cost allocation

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Address `activity-based-costing-calculate`.

| Rule | Where it is tested |
| --- | --- |
| A product takes the overhead it causes; what no product took is in `not_allocated`, and an unknown activity is named | `a_product_takes_what_it_causes` |
| The cost of one is money, and needs `units_produced` | `the_cost_of_one_is_money_and_needs_the_units` |
| An activity that is used needs a `driver_volume` | `an_activity_that_is_used_needs_to_know_how_often_in_all` |

Until 2026-12-27 `unit_costs` was the number of times activities were used.

Pinned source: [rust/crates/calculations/cost_accounting/src/activity_based.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/cost_accounting/src/activity_based.rs). Git blob `705c7e4e4279fccaa29410735924970f7fb00a50`.

**Observed at the pin.** calculate_abc divides pool by nonzero driver volume and sums unit/batch/product levels; unit cost uses summed unit drivers.

**Implementation and preservation contract.** Keep levels and denominator guard, no stock consumption or posting.

**Acceptance and floor.** Pinned rates10/100/0 and levels1000/500/500 give total2000 and unit100; zero-driver fixture separately.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).


## Activity based compatibility and qualified results

### Ownership

This file owns the source-backed compatibility requirements and scoped output semantics of activity based. The pinned source anchor is `rust/crates/calculations/cost_accounting/src/activity_based.rs`, line 10. Preserve its existing compatibility behavior.

### Does not own

This file does not own other owner state, an external provider operation, Accounting approval, or execution of an investment, purchase, settlement, posting, or filing.

### Invariants

Preserve legacy observations as distinct compatibility behavior. calculate_abc divides pool by nonzero driver volume and sums unit/batch/product levels; unit cost uses summed unit drivers. A synthetic fallback or incomplete basis must be identifiable and cannot become a qualified externally owned effect.

### Integration

~~~text
Typed synthetic cases with explicit effective cutoff and evidence version
   ↓
Activity based compatibility and qualified results
   ↓
Scoped activity based compatibility harness and independently qualified result reader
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

**Proposed; NotRun.** Pin this synthetic compatibility case: Pinned rates10/100/0 and levels1000/500/500 give total2000 and unit100; zero-driver fixture separately. Compare the qualified projection without applying an external effect; preserve any legacy fallback as explicitly unqualified.
