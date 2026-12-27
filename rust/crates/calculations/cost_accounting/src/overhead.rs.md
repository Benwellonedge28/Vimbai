# Absorption bases and attribution

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Moved on 2026-12-27. The rates are in `rust/crates/domains/costing/src/overhead_absorption.rs`, and the variances in [overhead_variance.rs](overhead_variance.rs.md). No address used this file.

Pinned source: [rust/crates/calculations/cost_accounting/src/overhead.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/cost_accounting/src/overhead.rs). Git blob `3946f459a763c136e78c7c3bd1b5bcf1fd235145`.

**Observed at the pin.** oar divides positive basis; cost helpers multiply by100; full analysis uses absolute total and Volume on ties, simple zero labels under_absorbed.

**Implementation and preservation contract.** Retain different units, optional formula fields, signs and zero labels. Attribution not causal proof or posting permission.

**Acceptance and floor.** 100/20 rate5 or cost500 percent; zero basis0; budget90 actual100 absorbed80 attribution tie Volume.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).


## Overhead legacy behavior and qualified evidence

### Ownership

This file owns the overhead interface compatibility and its qualified result evidence in this module. The pinned source anchor is `rust/crates/calculations/cost_accounting/src/overhead.rs`, line 21. Preserve its existing compatibility behavior.

### Does not own

This file does not own other crates’ authoritative state, external execution or universal rollout approval.

### Invariants

Preserve pinned observable compatibility. oar divides positive basis; cost helpers multiply by100; full analysis uses absolute total and Volume on ties, simple zero labels under_absorbed. Keep provenance and qualified result state explicit.

### Integration

~~~text
Scoped owner inputs and pinned module behavior
   ↓
Overhead legacy behavior and qualified evidence
   ↓
Overhead result reader and synthetic compatibility harness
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

**Proposed; NotRun.** 100/20 rate5 or cost500 percent; zero basis0; budget90 actual100 absorbed80 attribution tie Volume. Verify legacy compatibility separately and do not report an effect absent owner evidence.
