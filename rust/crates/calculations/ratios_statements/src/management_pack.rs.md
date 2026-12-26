# Dashboard and projection models

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Addresses `management-dashboard-generate` and `financial-planning-plan`.

| Rule | Where it is tested |
| --- | --- |
| Figures beside their targets, the best first; one without a target is `No Target` and does not count in the health | `figures_beside_their_targets` |
| A target is met before rounding | `a_target_is_met_by_the_figure_and_not_by_what_is_shown` |
| A plan of five years grows from the figures that were sent | `a_plan_grows_from_what_the_company_sent` |
| Without them the plan names what is missing and those lines are null | `a_plan_without_figures_makes_none_up` |
| A part of the revenue that cannot be right is refused | `a_plan_that_cannot_be_right_is_refused` |

The plan needs `revenue`, `revenue_growth` and `debt_ratio`, and for the costs, the purchases and the working capital either their part (`cost_ratio`, `capital_expenditure_ratio`, `working_capital_ratio`) or last year's amount (`costs`, `capital_expenditure`, `working_capital`). Until 2026-12-26 it made up sales of 10,000,000 that grew by a tenth, with costs of 70%.

Pinned source: [rust/crates/calculations/ratios_statements/src/management_pack.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/ratios_statements/src/management_pack.rs). Git blob `cbb4a1a2d58d7e56efbe141b50fa4d2d29a2664b`.

**Observed at the pin.** Dashboard requires metrics, raw bands >=100 Above and >=90 On; rounded stable rank top three and health share. Five-year plan defaults revenue10m growth10 percent and fixed cost/capex/working assumptions.

**Implementation and preservation contract.** Use implementation over ambiguous threshold prose and label projections not budgets or posted outcomes.

**Acceptance and floor.** 90 On,100 Above, zero target Below; default year1 revenue11m costs7.7m capex1.1m WC1.65m.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-100-CALCULATIONS-COVERAGE.md).


## Management pack legacy behavior and qualified evidence

### Ownership

This file owns the management pack interface compatibility and its qualified result evidence in this module. The pinned source anchor is `rust/crates/calculations/ratios_statements/src/management_pack.rs`, line 31. Preserve its existing compatibility behavior.

### Does not own

This file does not own other crates’ authoritative state, external execution or universal rollout approval.

### Invariants

Preserve pinned observable compatibility. Dashboard requires metrics, raw bands >=100 Above and >=90 On; rounded stable rank top three and health share. Five-year plan defaults revenue10m growth10 percent and fixed cost/capex/working assumptions. Keep provenance and qualified result state explicit.

### Integration

~~~text
Scoped owner inputs and pinned module behavior
   ↓
Management pack legacy behavior and qualified evidence
   ↓
Management pack result reader and synthetic compatibility harness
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

**Proposed; NotRun.** 90 On,100 Above, zero target Below; default year1 revenue11m costs7.7m capex1.1m WC1.65m. Verify legacy compatibility separately and do not report an effect absent owner evidence.
