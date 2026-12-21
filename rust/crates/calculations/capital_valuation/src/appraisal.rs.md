# Project appraisal compatibility

Pinned source: [rust/crates/calculations/capital_valuation/src/appraisal.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/capital_valuation/src/appraisal.rs). Git blob `21365c448a7e6bb9d12c27b77621dc3d24f4b5f0`.

**Observed at the pin.** project_appraisal scans first integer percent1–100 with nonpositive NPV else zero; payback interpolates but first-year recovery reads1; salvage plus empty flows missing-flow branch.

**Implementation and preservation contract.** Do not conflate integer ladder with solved root or payback with settlement.

**Acceptance and floor.** Investment100 and flow110: ladder10 and legacy first-year payback1; salvage without any flow safe failure.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-100-CALCULATIONS-COVERAGE.md).


## Appraisal compatibility and qualified results

### Ownership

This file owns the source-backed compatibility requirements and scoped output semantics of appraisal. The pinned source anchor is `rust/crates/calculations/capital_valuation/src/appraisal.rs`, line 22. Preserve its existing compatibility behavior.

### Does not own

This file does not own other owner state, an external provider operation, Accounting approval, or execution of an investment, purchase, settlement, posting, or filing.

### Invariants

Preserve legacy observations as distinct compatibility behavior. project_appraisal scans first integer percent1–100 with nonpositive NPV else zero; payback interpolates but first-year recovery reads1; salvage plus empty flows missing-flow branch. A synthetic fallback or incomplete basis must be identifiable and cannot become a qualified externally owned effect.

### Integration

~~~text
Typed synthetic cases with explicit effective cutoff and evidence version
   ↓
Appraisal compatibility and qualified results
   ↓
Scoped appraisal compatibility harness and independently qualified result reader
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

**Proposed; NotRun.** Pin this synthetic compatibility case: Investment100 and flow110: ladder10 and legacy first-year payback1; salvage without any flow safe failure. Compare the qualified projection without applying an external effect; preserve any legacy fallback as explicitly unqualified.
