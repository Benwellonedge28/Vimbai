# Exact decimal target costing

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Address `target-costing`.

| Rule | Where it is tested |
| --- | --- |
| The price less the margin; feasible when no more than 30 hundredths of the cost has to go | `a_target_cost_is_the_price_less_the_margin` |
| Every digit of a large price | `components_keep_their_share_of_a_large_total` |
| Each component gives up the same part, and nothing when the cost is low enough | `each_component_gives_up_the_same_part` |
| A figure nobody sent is named | `a_figure_nobody_sent_is_named` |
| Pairs keep their order | `component_pairs_keep_their_order` |

Pinned source: [rust/crates/calculations/cost_accounting/src/target_cost.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/cost_accounting/src/target_cost.rs). Git blob `fd705e028cb0c1af87e7776fc0288245eaa0a6d1`.

**Observed at the pin.** evaluate emits Money strings; rounds profit and target cost to cents and compares reduction to rounded 30 percent ceiling; preserves ordered components.

**Implementation and preservation contract.** Keep decimal precision and distinguish heuristic feasibility from actual budget authority.

**Acceptance and floor.** Large exact amount beyond f64, zero current cost, ordered component pairs and reconciliation.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).


## Target cost compatibility and qualified results

### Ownership

This file owns the source-backed compatibility requirements and scoped output semantics of target cost. The pinned source anchor is `rust/crates/calculations/cost_accounting/src/target_cost.rs`, line 14. Preserve its existing compatibility behavior.

### Does not own

This file does not own other owner state, an external provider operation, Accounting approval, or execution of an investment, purchase, settlement, posting, or filing.

### Invariants

Preserve legacy observations as distinct compatibility behavior. evaluate emits Money strings; rounds profit and target cost to cents and compares reduction to rounded 30 percent ceiling; preserves ordered components. A synthetic fallback or incomplete basis must be identifiable and cannot become a qualified externally owned effect.

### Integration

~~~text
Typed synthetic cases with explicit effective cutoff and evidence version
   ↓
Target cost compatibility and qualified results
   ↓
Scoped target cost compatibility harness and independently qualified result reader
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

**Proposed; NotRun.** Pin this synthetic compatibility case: Large exact amount beyond f64, zero current cost, ordered component pairs and reconciliation. Compare the qualified projection without applying an external effect; preserve any legacy fallback as explicitly unqualified.
