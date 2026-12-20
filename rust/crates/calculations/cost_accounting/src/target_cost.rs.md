# Exact decimal target costing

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
