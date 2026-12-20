# Caller-sourced group model

Pinned source: [rust/crates/calculations/group_accounting/src/consolidation.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/group_accounting/src/consolidation.rs). Git blob `cca1fc8106b0b4c21c4784b2cc164b4a22e619aa`.

**Observed at the pin.** consolidate combines supplied parent, weighted subsidiaries, intercompany adjustments and averaged NCI, without fabricated parent/cash-flow/split output.

**Implementation and preservation contract.** Preserve caller-sourced behavior; do not infer verified elimination/perimeter or authorize posting.

**Acceptance and floor.** Vary parent, add a subsidiary and internal sale, compare qualification basis separately.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).


## Consolidation legacy behavior and qualified evidence

### Ownership

This file owns the consolidation interface compatibility and its qualified result evidence in this module. The pinned source anchor is `rust/crates/calculations/group_accounting/src/consolidation.rs`, line 60. Preserve its existing compatibility behavior.

### Does not own

This file does not own other crates’ authoritative state, external execution or universal rollout approval.

### Invariants

Preserve pinned observable compatibility. consolidate combines supplied parent, weighted subsidiaries, intercompany adjustments and averaged NCI, without fabricated parent/cash-flow/split output. Keep provenance and qualified result state explicit.

### Integration

~~~text
Scoped owner inputs and pinned module behavior
   ↓
Consolidation legacy behavior and qualified evidence
   ↓
Consolidation result reader and synthetic compatibility harness
~~~

### Scalability

No semantic limit is imposed on scoped rows. Return capacity or incomplete state rather than silently truncate.

### Determinism

Freeze input edition, identity, applicable units and deterministic ordering at the owner boundary.

### Resource safety

Use safe Rust and bounded work; preserve prior authoritative records on error, stop or unavailable dependencies.

### Errors

Distinguish missing evidence, incompatible inputs, incomplete coverage and dependency unavailable.

### Serialization

Retain the current wire shape for compatibility; keep qualification and provenance explicit and distinguish missing from verified zero.

### Testing

**Proposed; NotRun.** Vary parent, add a subsidiary and internal sale, compare qualification basis separately. Verify legacy compatibility separately and do not report an effect absent owner evidence.
