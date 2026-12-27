# Department labour variance

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Moved on 2026-12-27 to `rust/crates/calculations/variance/src/labour.rs`, which has the same sums in exact decimals. They answer at `labour-variance-analyze` and `labour-variance-departments` now. No address used this file.

Pinned source: [rust/crates/calculations/cost_accounting/src/labour_variance.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/cost_accounting/src/labour_variance.rs). Git blob `f02bee20fd0d1f711b3551d5543208c622e7288b`.

**Observed at the pin.** analyse_labour_variance rate=(actual−standard)×hours and efficiency=(hours−flex hours)×standard; flexes on positive outputs, idle fixed zero.

**Implementation and preservation contract.** Retain sign and fallback; no measured idle time or payroll effect.

**Acceptance and floor.** Actual rate12 standard10 hours5 fallback4 gives rate10 efficiency10 cost20; positive-output and empty cases separate.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).


## Labour variance compatibility and qualified results

### Ownership

This file owns the source-backed compatibility requirements and scoped output semantics of labour variance. The pinned source anchor is `rust/crates/calculations/cost_accounting/src/labour_variance.rs`, line 12. Preserve its existing compatibility behavior.

### Does not own

This file does not own other owner state, an external provider operation, Accounting approval, or execution of an investment, purchase, settlement, posting, or filing.

### Invariants

Preserve legacy observations as distinct compatibility behavior. analyse_labour_variance rate=(actual−standard)×hours and efficiency=(hours−flex hours)×standard; flexes on positive outputs, idle fixed zero. A synthetic fallback or incomplete basis must be identifiable and cannot become a qualified externally owned effect.

### Integration

~~~text
Typed synthetic cases with explicit effective cutoff and evidence version
   ↓
Labour variance compatibility and qualified results
   ↓
Scoped labour variance compatibility harness and independently qualified result reader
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

**Proposed; NotRun.** Pin this synthetic compatibility case: Actual rate12 standard10 hours5 fallback4 gives rate10 efficiency10 cost20; positive-output and empty cases separate. Compare the qualified projection without applying an external effect; preserve any legacy fallback as explicitly unqualified.
