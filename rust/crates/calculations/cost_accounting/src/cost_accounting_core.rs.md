# Job and standard costing model

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Addresses `cost-accounting-job-cost` and `cost-accounting-standards`.

| Rule | Where it is tested |
| --- | --- |
| Direct costs, overhead for the hours and anything else; without units there is no cost for each | `everything_a_job_took` |
| What was spent less what that many units should have cost | `more_than_the_standard_is_above_zero` |

Pinned source: [rust/crates/calculations/cost_accounting/src/cost_accounting_core.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/cost_accounting/src/cost_accounting_core.rs). Git blob `6b75b2ac500575b2ff7bd31198b743765f08c5fe`.

**Observed at the pin.** calculate_job_cost adds direct, hours-times-overhead and additional amounts; standard_costing computes actual minus flexed standard by component.

**Implementation and preservation contract.** Preserve per-unit guard and distinct variance convention. No stock, time or journal confirmation.

**Acceptance and floor.** 100 materials+50 labor+20 overhead+30 extras=200, 20/unit at10 units; zero output branch and component120 minus100=20.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).


## Cost accounting core compatibility and qualified results

### Ownership

This file owns the source-backed compatibility requirements and scoped output semantics of cost accounting core. The pinned source anchor is `rust/crates/calculations/cost_accounting/src/cost_accounting_core.rs`, line 10. Preserve its existing compatibility behavior.

### Does not own

This file does not own other owner state, an external provider operation, Accounting approval, or execution of an investment, purchase, settlement, posting, or filing.

### Invariants

Preserve legacy observations as distinct compatibility behavior. calculate_job_cost adds direct, hours-times-overhead and additional amounts; standard_costing computes actual minus flexed standard by component. A synthetic fallback or incomplete basis must be identifiable and cannot become a qualified externally owned effect.

### Integration

~~~text
Typed synthetic cases with explicit effective cutoff and evidence version
   ↓
Cost accounting core compatibility and qualified results
   ↓
Scoped cost accounting core compatibility harness and independently qualified result reader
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

**Proposed; NotRun.** Pin this synthetic compatibility case: 100 materials+50 labor+20 overhead+30 extras=200, 20/unit at10 units; zero output branch and component120 minus100=20. Compare the qualified projection without applying an external effect; preserve any legacy fallback as explicitly unqualified.
