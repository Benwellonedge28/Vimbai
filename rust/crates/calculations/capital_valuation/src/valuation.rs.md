# Exact-money valuation models

Pinned source: [rust/crates/calculations/capital_valuation/src/valuation.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/capital_valuation/src/valuation.rs). Git blob `04ef39bed1e22525759c609a77e6762c4fb948c4`.

**Observed at the pin.** DCF uses Gordon terminal growth; comparables default10x EV/EBITDA and15x PE, dividend fixed12/5 rates, composite .4/.4/.2 without renormalizing and bounds .85/1.15.

**Implementation and preservation contract.** Preserve model and empty-range behavior without claiming market fair value.

**Acceptance and floor.** Absent comparables defaults, omitted model weights not normalized, empty range zero.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-100-CALCULATIONS-COVERAGE.md).


## Valuation compatibility and qualified results

### Ownership

This file owns the source-backed compatibility requirements and scoped output semantics of valuation. The pinned source anchor is `rust/crates/calculations/capital_valuation/src/valuation.rs`, line 37. Preserve its existing compatibility behavior.

### Does not own

This file does not own other owner state, an external provider operation, Accounting approval, or execution of an investment, purchase, settlement, posting, or filing.

### Invariants

Preserve legacy observations as distinct compatibility behavior. DCF uses Gordon terminal growth; comparables default10x EV/EBITDA and15x PE, dividend fixed12/5 rates, composite .4/.4/.2 without renormalizing and bounds .85/1.15. A synthetic fallback or incomplete basis must be identifiable and cannot become a qualified externally owned effect.

### Integration

~~~text
Typed synthetic cases with explicit effective cutoff and evidence version
   ↓
Valuation compatibility and qualified results
   ↓
Scoped valuation compatibility harness and independently qualified result reader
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

**Proposed; NotRun.** Pin this synthetic compatibility case: Absent comparables defaults, omitted model weights not normalized, empty range zero. Compare the qualified projection without applying an external effect; preserve any legacy fallback as explicitly unqualified.
