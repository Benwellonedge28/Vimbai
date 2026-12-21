# Ownership

This file owns the monitoring / meter reading meter observation record within physical energy flow. Input contract: meter reference, reading type, numeric reading, timestamp, unit and reset evidence. Return a typed meter reading record/result with its input revision references, applicability and evidence disposition; the meaning of this record is local to the named environmental module.

Master placement: `ENVIRONMENTAL-DESIGN.md`, line 1000, `rust/crates/domains/environmental/src/energy/monitoring/meter_reading.rs` (planned source).

# Does not own

This file does not own external authority, legal determinations, scientific model implementation, unit arithmetic, identity generation, money representation, financial recognition, journal mutation, settlement or permission decisions. Common supplies typed primitives, authoritative reference systems and reusable mathematical functions; other specialist domains retain their respective results.

# Invariants

- For monitoring / meter reading: cumulative readings distinguished from interval quantities; reset explicit.
- Energy carrier, direction, period, boundary, and gross/net basis are required; purchases, generation, storage, losses and exports cannot be conflated.
- The input and output retain Environmental record identity, Book/organisation scope, observation/effective time, source lineage and method revision where applicable. Missing, invalid, provisional and observed zero are not interchangeable.
- Corrected evidence supersedes a specific prior revision without rewriting past observations or issued outputs.

# Integration

```text
meter or generation evidence
    ↓
monitoring / meter reading (meter observation record)
    ↓
energy balance and reporting
```

Pass meter reference, reading type, numeric reading, timestamp, unit and reset evidence with explicit completeness and applicability. Emit evidence or a proposed result only, never an implicit external state transition.

# Scalability

No semantic limit is imposed on meter reading records or their referenced evidence. Stream by scope and stable identity; partition by period or subject only where doing so preserves the meter observation record invariants. Execution budgets and continuation are explicit rather than a fixed business limit.

# Determinism

Pin input identities and versions, declared method and applicable reference versions. Canonically order by scope, time, source identity and revision, never arrival order. For monitoring / meter reading, cumulative readings distinguished from interval quantities; reset explicit. If the applicable method or evidence changes, emit a new edition rather than replacing the old result.

# Resource safety

Safe Rust only. Use bounded work buffers, incremental evidence traversal and cancellation checkpoints. Return incomplete with an explicit continuation/remaining member set when resource policy prevents completion; never present a partial meter reading result as complete. Do not request unrelated records or sensitive details when a scoped reference suffices.

# Errors

Return structured findings for missing meter reading evidence, incompatible quantity or scope, invalid revision, unsupported methodology, and incomplete work. Distinguish an absent input from an explicitly invalid or zero result; surface unresolved references rather than manufacturing defaults. Findings retain the offending record and field identity without unnecessary sensitive values.

# Serialization

Persist a versioned typed representation for monitoring / meter reading: meter reference, reading type, numeric reading, timestamp, unit and reset evidence; include provenance and disposition. Preserve exact numerical strings/authoritative numeric representations and unit identity without lossy floating-point or arbitrary rounding. Unknown versions and extensions are explicitly unsupported or preserved as opaque, never silently interpreted.

# Testing

Proposed fixture E139-5931 (NotRun): compare reading decreases after reported reset; require distinct or unresolved dispositions as dictated by the invariant: cumulative readings distinguished from interval quantities; reset explicit. For the energy boundary also verify that import and export of the same quantity do not cancel evidence identity. Replay identical inputs in reverse delivery order and require identical canonical outputs with no duplicate effect; verify missing evidence, incompatible scope and cancellation do not report completion. These are acceptance specifications, not executed tests.
