# Project estimates and WIP compatibility

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Addresses `project-accounting-costs`, `project-accounting-budget` and `project-accounting-wip`.

| Rule | Where it is tested |
| --- | --- |
| The margin is the profit as a part of what is billed. It left the work out before | `the_margin_and_the_profit_agree` |
| Hours without `labor_rate` have no cost. They cost 75 before | `work_without_a_rate_has_no_cost` |
| What remains of a budget is what was not spent. It was the contingency before | `what_remains_of_a_budget_is_what_was_not_spent` |
| Work in progress is billed with its own `markup`. It was 30% before | `work_in_progress_is_billed_with_its_own_markup` |

Pinned source: [rust/crates/calculations/reporting/src/project_accounting.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/reporting/src/project_accounting.rs). Git blob `c126d35a853bb4a07cc2946f08604aa88eb289e7`.

**Observed at the pin.** costs, budget and wip retain legacy labour75 per hour, utilization85.5, contingency labelled remaining, and differing margin/profit bases.

**Implementation and preservation contract.** Retain compatibility labels and exposed values; not actual wage rate, utilization measurement or spending authorization.

**Acceptance and floor.** Vary labour hours and verify fixed rate impact, fixture with no evidence still has legacy utilization display, budget remaining reconciles to modeled contingency.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).


## Project accounting compatibility and qualified results

### Ownership

This file owns the source-backed compatibility requirements and scoped output semantics of project accounting. The pinned source anchor is `rust/crates/calculations/reporting/src/project_accounting.rs`, line 14. Preserve its existing compatibility behavior.

### Does not own

This file does not own other owner state, an external provider operation, Accounting approval, or execution of an investment, purchase, settlement, posting, or filing.

### Invariants

Preserve legacy observations as distinct compatibility behavior. costs, budget and wip retain legacy labour75 per hour, utilization85.5, contingency labelled remaining, and differing margin/profit bases. A synthetic fallback or incomplete basis must be identifiable and cannot become a qualified externally owned effect.

### Integration

~~~text
Typed synthetic cases with explicit effective cutoff and evidence version
   ↓
Project accounting compatibility and qualified results
   ↓
Scoped project accounting compatibility harness and independently qualified result reader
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

**Proposed; NotRun.** Pin this synthetic compatibility case: Vary labour hours and verify fixed rate impact, fixture with no evidence still has legacy utilization display, budget remaining reconciles to modeled contingency. Compare the qualified projection without applying an external effect; preserve any legacy fallback as explicitly unqualified.
