# Cost JSON compatibility facade

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Taken apart on 2026-12-27. Each file reads its own question and writes its own answer, at the same addresses as before. Adding a cost to a job is in `rust/crates/domains/costing/src/job_costing.rs`.

Pinned source: [rust/crates/calculations/cost_accounting/src/wire.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/cost_accounting/src/wire.rs). Git blob `d7deb29b2f1f6cc6d43857dd127e7b8a9814d86a`.

**Observed at the pin.** Named adapters deserialize request fields/defaults and delegate ABC, throughput, production, standard, actual, prime and other modules.

**Implementation and preservation contract.** Preserve endpoint-specific wire/default/result/error shapes. No route or journal authority implied.

**Acceptance and floor.** Compare adapter to typed functions, omitted defaultable field vs wrong type, and representations of precision-sensitive values.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).


## Wire compatibility and qualified results

### Ownership

This file owns the source-backed compatibility requirements and scoped output semantics of wire. The pinned source anchor is `rust/crates/calculations/cost_accounting/src/wire.rs`, line 37. Preserve its existing compatibility behavior.

### Does not own

This file does not own other owner state, an external provider operation, Accounting approval, or execution of an investment, purchase, settlement, posting, or filing.

### Invariants

Preserve legacy observations as distinct compatibility behavior. Named adapters deserialize request fields/defaults and delegate ABC, throughput, production, standard, actual, prime and other modules. A synthetic fallback or incomplete basis must be identifiable and cannot become a qualified externally owned effect.

### Integration

~~~text
Typed synthetic cases with explicit effective cutoff and evidence version
   ↓
Wire compatibility and qualified results
   ↓
Scoped wire compatibility harness and independently qualified result reader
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

**Proposed; NotRun.** Pin this synthetic compatibility case: Compare adapter to typed functions, omitted defaultable field vs wrong type, and representations of precision-sensitive values. Compare the qualified projection without applying an external effect; preserve any legacy fallback as explicitly unqualified.
