# Prioritized capital budget

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

| Rule | Where it is tested |
| --- | --- |
| A project's cost, yearly cash and life, and the budget, are needed. Until 2026-12-27 a project without a cost was free and was funded first | `a_project_without_its_cost_is_refused_and_not_free` |

Pinned source: [rust/crates/calculations/budgeting/src/capex.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/budgeting/src/capex.rs). Git blob `4b420ec338b543c2a9b04b4029b413d8ebcd610c`.

**Observed at the pin.** prepare_capex_budget funds whole investments in ascending priority using Common Money; deferred when budget insufficient. Expected ROI averages all submitted projects.

**Implementation and preservation contract.** Preserve difference between funded payback and all-project ROI and exact conversion; output not commitment.

**Acceptance and floor.** Pinned fixture funds B not A, B payback3 and ROI66.67; aggregate expected58.33. Funded zero return reports payback0 and ROI−100.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-096-CALCULATIONS-COVERAGE.md).


## Capex compatibility and qualified results

### Ownership

This file owns the source-backed compatibility requirements and scoped output semantics of capex. The pinned source anchor is `rust/crates/calculations/budgeting/src/capex.rs`, line 22. Preserve its existing compatibility behavior.

### Does not own

This file does not own other owner state, an external provider operation, Accounting approval, or execution of an investment, purchase, settlement, posting, or filing.

### Invariants

Preserve legacy observations as distinct compatibility behavior. prepare_capex_budget funds whole investments in ascending priority using Common Money; deferred when budget insufficient. Expected ROI averages all submitted projects. A synthetic fallback or incomplete basis must be identifiable and cannot become a qualified externally owned effect.

### Integration

~~~text
Typed synthetic cases with explicit effective cutoff and evidence version
   ↓
Capex compatibility and qualified results
   ↓
Scoped capex compatibility harness and independently qualified result reader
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

**Proposed; NotRun.** Pin this synthetic compatibility case: Pinned fixture funds B not A, B payback3 and ROI66.67; aggregate expected58.33. Funded zero return reports payback0 and ROI−100. Compare the qualified projection without applying an external effect; preserve any legacy fallback as explicitly unqualified.
