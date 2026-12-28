# Management variance summary

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The pack for the managers. Address `management-report-generate`.

| Rule | Where it is tested |
| --- | --- |
| A cost above its budget is bad. It was favourable before | `a_cost_above_its_budget_is_bad` |
| The figures at the top; `forecast_accuracy` needs `revenue_forecast` | `the_figures_at_the_top` |
| Without a budget there is no variance | `without_a_budget_there_is_no_variance` |
| A line more than 5% worse than its budget is reported; `cost_lines` names the costs | `a_line_much_worse_than_its_budget_is_reported` |
| Exactly the budget is on budget | `exactly_the_budget_is_on_budget` |

Pinned source: [rust/crates/calculations/reporting/src/management.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/reporting/src/management.rs). Git blob `d1952773366df64ec3d8c4b1dbb72723612aa1c7`.

**Observed at the pin.** generate_management_report iterates actuals in caller arrival order; two budgets have legacy fallback1; generates performance summary/KPIs.

**Implementation and preservation contract.** Preserve actual ordering and fallback without claiming missing budget was supplied or that report attests accounting state.

**Acceptance and floor.** Reordered actuals preserve consumption order; zero/missing budgets and one negative variance pin shape and denominator behavior.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).


## Management compatibility and qualified results

### Ownership

This file owns the source-backed compatibility requirements and scoped output semantics of management. The pinned source anchor is `rust/crates/calculations/reporting/src/management.rs`, line 13. Preserve its existing compatibility behavior.

### Does not own

This file does not own other owner state, an external provider operation, Accounting approval, or execution of an investment, purchase, settlement, posting, or filing.

### Invariants

Preserve legacy observations as distinct compatibility behavior. generate_management_report iterates actuals in caller arrival order; two budgets have legacy fallback1; generates performance summary/KPIs. A synthetic fallback or incomplete basis must be identifiable and cannot become a qualified externally owned effect.

### Integration

~~~text
Typed synthetic cases with explicit effective cutoff and evidence version
   ↓
Management compatibility and qualified results
   ↓
Scoped management compatibility harness and independently qualified result reader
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

**Proposed; NotRun.** Pin this synthetic compatibility case: Reordered actuals preserve consumption order; zero/missing budgets and one negative variance pin shape and denominator behavior. Compare the qualified projection without applying an external effect; preserve any legacy fallback as explicitly unqualified.
