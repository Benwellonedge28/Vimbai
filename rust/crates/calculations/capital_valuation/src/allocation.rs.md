# Allocation and rationing compatibility

Pinned source: [rust/crates/calculations/capital_valuation/src/allocation.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/capital_valuation/src/allocation.rs). Git blob `28baafa2a445a273d10d81512f66030e4613015d`.

**Observed at the pin.** tactical_allocation multiplies aggressive weights by105 and others by.95; rationing greedily ranks NPV×.6 plus strategic value×4000 and models IRR via eight-step ladder.

**Implementation and preservation contract.** Preserve anomalous scale and greedy ordering without implying optimal investment or authorization.

**Acceptance and floor.** Weight10 gives1050 versus9.5; limited budget selects top-ranked affordable item, no actual capital allocation.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-100-CALCULATIONS-COVERAGE.md).


## Allocation compatibility and qualified results

### Ownership

This file owns the source-backed compatibility requirements and scoped output semantics of allocation. The pinned source anchor is `rust/crates/calculations/capital_valuation/src/allocation.rs`, line 21. Preserve its existing compatibility behavior.

### Does not own

This file does not own other owner state, an external provider operation, Accounting approval, or execution of an investment, purchase, settlement, posting, or filing.

### Invariants

Preserve legacy observations as distinct compatibility behavior. tactical_allocation multiplies aggressive weights by105 and others by.95; rationing greedily ranks NPV×.6 plus strategic value×4000 and models IRR via eight-step ladder. A synthetic fallback or incomplete basis must be identifiable and cannot become a qualified externally owned effect.

### Integration

~~~text
Typed synthetic cases with explicit effective cutoff and evidence version
   ↓
Allocation compatibility and qualified results
   ↓
Scoped allocation compatibility harness and independently qualified result reader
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

**Proposed; NotRun.** Pin this synthetic compatibility case: Weight10 gives1050 versus9.5; limited budget selects top-ranked affordable item, no actual capital allocation. Compare the qualified projection without applying an external effect; preserve any legacy fallback as explicitly unqualified.
