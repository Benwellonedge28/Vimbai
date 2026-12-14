# Cost Accounting internal reconciliation — Revision 79

Baseline: ba0466dca2a0e33d60f482d6bab25210bc2128e7. Evidence: package design inventory, reconciliation/COSTING-DOMAIN-BOUNDARY.md, MANUFACTURING-DOMAIN-BOUNDARY.md and UNITS-DESIGN-COMPARISON.md. Design-level retention supported for equivalent units, activity-based costing and pure job settlement; not certification of source equivalence. Earlier blanket migration candidate designation is superseded for these specialist capabilities. All other retention conditional on semantic comparison.

## Individual paths
| Path | Disposition |
|---|---|
| `cost_accounting/Cargo.toml` | Preserve manifest |
| `cost_accounting/src/lib.rs` | Pure public interface |
| `cost_accounting/src/absorption.rs` | Specialist absorption |
| `cost_accounting/src/activity_based.rs` | Strengthen existing ABC |
| `cost_accounting/src/actual_cost.rs` | Pure cost composition |
| `cost_accounting/src/budgeted_cost.rs` | Compare Budgeting |
| `cost_accounting/src/cost_accounting_core.rs` | Unique numerical primitives only |
| `cost_accounting/src/cost_centre.rs` | Costing owns objects; allocation only |
| `cost_accounting/src/cost_of_capital.rs` | Delegate Financial Mathematics |
| `cost_accounting/src/equivalent_units.rs` | Retain authoritative equivalent units |
| `cost_accounting/src/job_costing.rs` | Preserve settle and JobSettlement |
| `cost_accounting/src/labour_variance.rs` | Consolidate Variance |
| `cost_accounting/src/lifecycle.rs` | Delegate discounting; unique composition only |
| `cost_accounting/src/limiting_factor.rs` | Delegate optimisation Statistics |
| `cost_accounting/src/make_or_buy.rs` | Numerical comparison only |
| `cost_accounting/src/margin_safety.rs` | Compare Performance Measures |
| `cost_accounting/src/marginal.rs` | Contribution mathematics |
| `cost_accounting/src/material_variance.rs` | Consolidate Variance |
| `cost_accounting/src/order_acceptance.rs` | Relocate decision; preserve numerical comparison |
| `cost_accounting/src/overhead.rs` | Consolidate overhead formulas |
| `cost_accounting/src/overhead_apportionment.rs` | Specialist allocation composition |
| `cost_accounting/src/overhead_variance.rs` | Consolidate Variance |
| `cost_accounting/src/prime_cost.rs` | Pure cost composition |
| `cost_accounting/src/standard_cost.rs` | Pure arithmetic; supplied standards |
| `cost_accounting/src/target_cost.rs` | Compare target_costing |
| `cost_accounting/src/target_costing.rs` | One target cost implementation |
| `cost_accounting/src/throughput.rs` | Specialist throughput |
| `cost_accounting/src/total_production_cost.rs` | Pure production cost composition |
| `cost_accounting/src/wire.rs` | Compatibility; canonical encoding |
| `cost_accounting/src/process_costing/mod.rs` | Candidate process facade |
| `cost_accounting/src/process_costing/fifo.rs` | FIFO process equivalent units, not inventory FIFO |
| `cost_accounting/src/process_costing/weighted_average.rs` | Weighted average process equivalent units |
| `cost_accounting/src/process_costing/normal_loss.rs` | Supplied normal loss method |
| `cost_accounting/src/process_costing/abnormal_loss.rs` | Supplied abnormal loss method |
| `cost_accounting/src/joint_products/mod.rs` | Candidate joint cost facade |
| `cost_accounting/src/joint_products/physical_units.rs` | Physical weights via Units and allocation |
| `cost_accounting/src/joint_products/sales_value.rs` | Supplied sales values and allocation |
| `cost_accounting/src/joint_products/net_realizable_value.rs` | Supplied NRV from Valuation; allocation only |
| `cost_accounting/src/capacity/mod.rs` | Candidate capacity facade |
| `cost_accounting/src/capacity/idle_capacity.rs` | Idle capacity arithmetic |
| `cost_accounting/src/capacity/practical_capacity.rs` | Supplied practical capacity arithmetic |
| `cost_accounting/src/optimization/mod.rs` | No generic solver facade |
| `cost_accounting/src/optimization/product_mix.rs` | Specialist formulation; Statistics solver |
| `cost_accounting/src/optimization/constraint_models.rs` | Constraints supplied; Statistics solver |
| `cost_accounting/src/optimization/relevant_cost.rs` | Numerical relevant cost comparison only |
| `cost_accounting/tests/allocation_conservation.rs` | Conservation tests |
| `cost_accounting/tests/process_costing.rs` | Process cost tests |
| `cost_accounting/tests/variance_consistency.rs` | Cross-package variance parity tests |

## Numerical acceptance vectors
| Case | Inputs | Expected |
|---|---|---|
| Weighted average conversion equivalent units | 800 complete, 200 at 50% | 900 |
| FIFO conversion equivalent units | 100 opening at 40%, 700 started and completed, 200 closing at 50% | 860 |
| ABC | pool 120, drivers 2:1 | 80, 40 |
| Absorption | overhead 1200, capacity 300 hours | 4/hour |
| Job settlement | supplied costs 60 and 40 | 100 conserved |
| Material price variance | actual quantity 10, actual price 12, standard 10 | +20 actual minus standard |
| Target cost | selling price 100, target margin 20% of sales | 80 |
| Contribution | price 12, variable cost 7 | 5/unit |
| Break-even | fixed 100, contribution 5 | 20 units |
| Zero driver denominator | nonzero pool, zero drivers | typed undefined unless explicit valid allocation method supplied |

FIFO opening completion is incremental; material and conversion completion separate. Process cost reconciliation must conserve input quantities and costs including supplied loss treatment; never silently discard residuals. Joint cost allocations use supplied compatible weights and canonical allocation, not a second NRV model. Exact Money, canonical quantities, explicit rounding and residual distribution. No universal precision ceiling. No state, posting, policy selection, authorisation, scheduling or cost-object registry. Costing owns method selection, cost objects and allocation policy; Accounting owns recognition; Inventory owns stock facts; Manufacturing owns production evidence. Preserve settle/JobSettlement consumer compatibility. Variance sign and decomposition must match one canonical implementation; do not remove duplicates until parity. Missing Common APIs block migration, no local fallback. OVL-063,064,079,116,210 remain open. No source changes or deletion authorised.
