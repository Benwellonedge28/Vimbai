# Production cost and WIP bridge

Pinned source: [rust/crates/calculations/cost_accounting/src/total_production_cost.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/cost_accounting/src/total_production_cost.rs). Git blob `77008829cd5f251f1cde24d55f5cf330627f52f2`.

**Observed at the pin.** Adds direct costs and overhead plus opening less closing WIP; unit cost guarded for positive units.

**Implementation and preservation contract.** Preserve signs and output shape; supplied WIP alone not actual inventory or financial posting.

**Acceptance and floor.** Prime35 overhead10 opening8 closing3 gives50; zero unit guard.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).


## Total production cost legacy behavior and qualified evidence

### Ownership

This file owns the total production cost interface compatibility and its qualified result evidence in this module. The pinned source anchor is `rust/crates/calculations/cost_accounting/src/total_production_cost.rs`, line 35. Preserve its existing compatibility behavior.

### Does not own

This file does not own other crates’ authoritative state, external execution or universal rollout approval.

### Invariants

Preserve pinned observable compatibility. Adds direct costs and overhead plus opening less closing WIP; unit cost guarded for positive units. Keep provenance and qualified result state explicit.

### Integration

~~~text
Scoped owner inputs and pinned module behavior
   ↓
Total production cost legacy behavior and qualified evidence
   ↓
Total production cost result reader and synthetic compatibility harness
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

**Proposed; NotRun.** Prime35 overhead10 opening8 closing3 gives50; zero unit guard. Verify legacy compatibility separately and do not report an effect absent owner evidence.
