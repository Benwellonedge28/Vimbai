# Ownership

This file owns the pollutant threshold threshold reference within pollutant release and contamination evidence. Input contract: property, compatible unit, comparator, rule version and applicability interval. Return a typed pollutant threshold record/result with its input revision references, applicability and evidence disposition; the meaning of this record is local to the named environmental module.

Master placement: `ENVIRONMENTAL-DESIGN.md`, line 1502, `rust/crates/domains/environmental/src/pollution/pollutant_threshold.rs` (planned source).

# Does not own

This file does not own external authority, legal determinations, scientific model implementation, unit arithmetic, identity generation, money representation, financial recognition, journal mutation, settlement or permission decisions. Common supplies typed primitives, authoritative reference systems and reusable mathematical functions; other specialist domains retain their respective results.

# Invariants

- For pollutant threshold: threshold exceedance is not independent compliance determination.
- Pollutant identity, medium, measured concentration vs load, sampling interval and evidence status are distinct; threshold is versioned reference.
- The input and output retain Environmental record identity, Book/organisation scope, observation/effective time, source lineage and method revision where applicable. Missing, invalid, provisional and observed zero are not interchangeable.
- Corrected evidence supersedes a specific prior revision without rewriting past observations or issued outputs.

# Integration

```text
scoped pollutant observations and incident records
    ↓
pollutant threshold (threshold reference)
    ↓
pollution inventory and remediation assessment
```

Pass property, compatible unit, comparator, rule version and applicability interval with explicit completeness and applicability. Emit evidence or a proposed result only, never an implicit external state transition.

# Scalability

No semantic limit is imposed on pollutant threshold records or their referenced evidence. Stream by scope and stable identity; partition by period or subject only where doing so preserves the threshold reference invariants. Execution budgets and continuation are explicit rather than a fixed business limit.

# Determinism

Pin input identities and versions, declared method and applicable reference versions. Canonically order by scope, time, source identity and revision, never arrival order. For pollutant threshold, threshold exceedance is not independent compliance determination. If the applicable method or evidence changes, emit a new edition rather than replacing the old result.

# Resource safety

Safe Rust only. Use bounded work buffers, incremental evidence traversal and cancellation checkpoints. Return incomplete with an explicit continuation/remaining member set when resource policy prevents completion; never present a partial pollutant threshold result as complete. Do not request unrelated records or sensitive details when a scoped reference suffices.

# Errors

Return structured findings for missing pollutant threshold evidence, incompatible quantity or scope, invalid revision, unsupported methodology, and incomplete work. Distinguish an absent input from an explicitly invalid or zero result; surface unresolved references rather than manufacturing defaults. Findings retain the offending record and field identity without unnecessary sensitive values.

# Serialization

Persist a versioned typed representation for pollutant threshold: property, compatible unit, comparator, rule version and applicability interval; include provenance and disposition. Preserve exact numerical strings/authoritative numeric representations and unit identity without lossy floating-point or arbitrary rounding. Unknown versions and extensions are explicitly unsupported or preserved as opaque, never silently interpreted.

# Testing

Proposed fixture E138-6506 (NotRun): compare same measured number under different threshold revision; require distinct or unresolved dispositions as dictated by the invariant: threshold exceedance is not independent compliance determination. For the pollution boundary also verify that concentration result cannot be treated as total pollutant mass. Replay identical inputs in reverse delivery order and require identical canonical outputs with no duplicate effect; verify missing evidence, incompatible scope and cancellation do not report completion. These are acceptance specifications, not executed tests.
