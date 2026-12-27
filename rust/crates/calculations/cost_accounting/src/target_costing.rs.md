# Floating target-cost compatibility

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Moved on 2026-12-27 to [target_cost.rs](target_cost.rs.md), which has the same sum in exact decimals. No address used this file.

Pinned source: [rust/crates/calculations/cost_accounting/src/target_costing.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/cost_accounting/src/target_costing.rs). Git blob `7f3060d558f68d68cb49ebcb6c6866286b42b554`.

**Observed at the pin.** calculate_target_cost subtracts desired margin, guards zero current denominator and treats reductions up to30 percent feasible; component proportions use component totals.

**Implementation and preservation contract.** Preserve legacy float surface independently of decimal target_cost. No funding qualification.

**Acceptance and floor.** Reduction just above/equal30 percent, zero current cost and component-share response.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).


## Target costing compatibility and qualified results

### Ownership

This file owns the source-backed compatibility requirements and scoped output semantics of target costing. The pinned source anchor is `rust/crates/calculations/cost_accounting/src/target_costing.rs`, line 9. Preserve its existing compatibility behavior.

### Does not own

This file does not own other owner state, an external provider operation, Accounting approval, or execution of an investment, purchase, settlement, posting, or filing.

### Invariants

Preserve legacy observations as distinct compatibility behavior. calculate_target_cost subtracts desired margin, guards zero current denominator and treats reductions up to30 percent feasible; component proportions use component totals. A synthetic fallback or incomplete basis must be identifiable and cannot become a qualified externally owned effect.

### Integration

~~~text
Typed synthetic cases with explicit effective cutoff and evidence version
   ↓
Target costing compatibility and qualified results
   ↓
Scoped target costing compatibility harness and independently qualified result reader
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

**Proposed; NotRun.** Pin this synthetic compatibility case: Reduction just above/equal30 percent, zero current cost and component-share response. Compare the qualified projection without applying an external effect; preserve any legacy fallback as explicitly unqualified.
