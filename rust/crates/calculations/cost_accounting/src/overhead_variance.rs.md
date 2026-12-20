# Capacity and overhead variance

Pinned source: [rust/crates/calculations/cost_accounting/src/overhead_variance.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/cost_accounting/src/overhead_variance.rs). Git blob `dd6241a2df2478db7a0a88f18e73c5b0f84b5ca8`.

**Observed at the pin.** Capacity uses rate×(actual−budget); comprehensive tracks absorbed−actual and separate spending/volume; adjustment reports net over−under plus treatment label.

**Implementation and preservation contract.** Preserve signs and zero under_absorbed; arbitrary supplied inputs may not reconcile and labels do not authorize write-offs.

**Acceptance and floor.** Rate5 capacity10/8 gives idle2, variance−10; equal absorbed/actual zero under_absorbed; over5 under8 net−3.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).


## Overhead variance compatibility and qualified results

### Ownership

This file owns the source-backed compatibility requirements and scoped output semantics of overhead variance. The pinned source anchor is `rust/crates/calculations/cost_accounting/src/overhead_variance.rs`, line 15. Preserve its existing compatibility behavior.

### Does not own

This file does not own other owner state, an external provider operation, Accounting approval, or execution of an investment, purchase, settlement, posting, or filing.

### Invariants

Preserve legacy observations as distinct compatibility behavior. Capacity uses rate×(actual−budget); comprehensive tracks absorbed−actual and separate spending/volume; adjustment reports net over−under plus treatment label. A synthetic fallback or incomplete basis must be identifiable and cannot become a qualified externally owned effect.

### Integration

~~~text
Typed synthetic cases with explicit effective cutoff and evidence version
   ↓
Overhead variance compatibility and qualified results
   ↓
Scoped overhead variance compatibility harness and independently qualified result reader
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

**Proposed; NotRun.** Pin this synthetic compatibility case: Rate5 capacity10/8 gives idle2, variance−10; equal absorbed/actual zero under_absorbed; over5 under8 net−3. Compare the qualified projection without applying an external effect; preserve any legacy fallback as explicitly unqualified.
