# Working capital and factoring projections

Pinned source: [rust/crates/calculations/ratios_statements/src/working_capital.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/ratios_statements/src/working_capital.rs). Git blob `3f82e6ca58fd64e7f029a746f34be29f26c786ad`.

**Observed at the pin.** Four typed interfaces for analysis, financing, factoring and optimization; only optimization errors on missing/zero required denominators.

**Implementation and preservation contract.** Retain distinct fallback and displayed precision, no loan, settlement or assignment authority.

**Acceptance and floor.** Working capital200000, cycle48.67; factoring net78000 cost3000 annual23.7 percent; field-specific zero error.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-100-CALCULATIONS-COVERAGE.md).


## Working capital compatibility and qualified results

### Ownership

This file owns the source-backed compatibility requirements and scoped output semantics of working capital. The pinned source anchor is `rust/crates/calculations/ratios_statements/src/working_capital.rs`, line 7. Preserve its existing compatibility behavior.

### Does not own

This file does not own other owner state, an external provider operation, Accounting approval, or execution of an investment, purchase, settlement, posting, or filing.

### Invariants

Preserve legacy observations as distinct compatibility behavior. Four typed interfaces for analysis, financing, factoring and optimization; only optimization errors on missing/zero required denominators. A synthetic fallback or incomplete basis must be identifiable and cannot become a qualified externally owned effect.

### Integration

~~~text
Typed synthetic cases with explicit effective cutoff and evidence version
   ↓
Working capital compatibility and qualified results
   ↓
Scoped working capital compatibility harness and independently qualified result reader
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

**Proposed; NotRun.** Pin this synthetic compatibility case: Working capital200000, cycle48.67; factoring net78000 cost3000 annual23.7 percent; field-specific zero error. Compare the qualified projection without applying an external effect; preserve any legacy fallback as explicitly unqualified.
