# Ownership

This file owns the historical extent spatial extent measurement within land condition and area evidence. Input contract: geometry revision, area unit, reference coordinates, period and method. Return a typed historical extent record/result with its input revision references, applicability and evidence disposition; the meaning of this record is local to the named environmental module.

Master placement: `ENVIRONMENTAL-DESIGN.md`, line 1124, `rust/crates/domains/environmental/src/land/historical_extent.rs` (planned source).

# Does not own

This file does not own external authority, legal determinations, scientific model implementation, unit arithmetic, identity generation, money representation, financial recognition, journal mutation, settlement or permission decisions. Common supplies typed primitives, authoritative reference systems and reusable mathematical functions; other specialist domains retain their respective results.

# Invariants

- For historical extent: spatial overlap must be handled before summation.
- Geometry revision, land classification and observation interval are explicit; overlapping area measurements may not be naively added.
- The input and output retain Environmental record identity, Book/organisation scope, observation/effective time, source lineage and method revision where applicable. Missing, invalid, provisional and observed zero are not interchangeable.
- Corrected evidence supersedes a specific prior revision without rewriting past observations or issued outputs.

# Integration

```text
spatially scoped land observation
    ↓
historical extent (spatial extent measurement)
    ↓
land accounts and restoration inputs
```

Pass geometry revision, area unit, reference coordinates, period and method with explicit completeness and applicability. Emit evidence or a proposed result only, never an implicit external state transition.

# Scalability

No semantic limit is imposed on historical extent records or their referenced evidence. Stream by scope and stable identity; partition by period or subject only where doing so preserves the spatial extent measurement invariants. Execution budgets and continuation are explicit rather than a fixed business limit.

# Determinism

Pin input identities and versions, declared method and applicable reference versions. Canonically order by scope, time, source identity and revision, never arrival order. For historical extent, spatial overlap must be handled before summation. If the applicable method or evidence changes, emit a new edition rather than replacing the old result.

# Resource safety

Safe Rust only. Use bounded work buffers, incremental evidence traversal and cancellation checkpoints. Return incomplete with an explicit continuation/remaining member set when resource policy prevents completion; never present a partial historical extent result as complete. Do not request unrelated records or sensitive details when a scoped reference suffices.

# Errors

Return structured findings for missing historical extent evidence, incompatible quantity or scope, invalid revision, unsupported methodology, and incomplete work. Distinguish an absent input from an explicitly invalid or zero result; surface unresolved references rather than manufacturing defaults. Findings retain the offending record and field identity without unnecessary sensitive values.

# Serialization

Persist a versioned typed representation for historical extent: geometry revision, area unit, reference coordinates, period and method; include provenance and disposition. Preserve exact numerical strings/authoritative numeric representations and unit identity without lossy floating-point or arbitrary rounding. Unknown versions and extensions are explicitly unsupported or preserved as opaque, never silently interpreted.

# Testing

Proposed fixture E138-6221 (NotRun): compare overlapping extent geometries; require distinct or unresolved dispositions as dictated by the invariant: spatial overlap must be handled before summation. For the land boundary also verify that two partially overlapping parcels cannot be summed without a declared partition. Replay identical inputs in reverse delivery order and require identical canonical outputs with no duplicate effect; verify missing evidence, incompatible scope and cancellation do not report completion. These are acceptance specifications, not executed tests.
