# Ownership

This file owns the pollutant load mass load evidence within pollutant release and contamination evidence. Input contract: pollutant identity, measured mass or method-derived load, interval, medium and uncertainty. Return a typed pollutant load record/result with its input revision references, applicability and evidence disposition; the meaning of this record is local to the named environmental module.

Master placement: `ENVIRONMENTAL-DESIGN.md`, line 1493, `rust/crates/domains/environmental/src/pollution/pollutant_load.rs` (planned source).

# Does not own

This file does not own external authority, legal determinations, scientific model implementation, unit arithmetic, identity generation, money representation, financial recognition, journal mutation, settlement or permission decisions. Common supplies typed primitives, authoritative reference systems and reusable mathematical functions; other specialist domains retain their respective results.

# Invariants

- For pollutant load: concentration alone not load.
- Pollutant identity, medium, measured concentration vs load, sampling interval and evidence status are distinct; threshold is versioned reference.
- The input and output retain Environmental record identity, Book/organisation scope, observation/effective time, source lineage and method revision where applicable. Missing, invalid, provisional and observed zero are not interchangeable.
- Corrected evidence supersedes a specific prior revision without rewriting past observations or issued outputs.

# Integration

```text
scoped pollutant observations and incident records
    ↓
pollutant load (mass load evidence)
    ↓
pollution inventory and remediation assessment
```

Pass pollutant identity, measured mass or method-derived load, interval, medium and uncertainty with explicit completeness and applicability. Emit evidence or a proposed result only, never an implicit external state transition.

# Scalability

No semantic limit is imposed on pollutant load records or their referenced evidence. Stream by scope and stable identity; partition by period or subject only where doing so preserves the mass load evidence invariants. Execution budgets and continuation are explicit rather than a fixed business limit.

# Determinism

Pin input identities and versions, declared method and applicable reference versions. Canonically order by scope, time, source identity and revision, never arrival order. For pollutant load, concentration alone not load. If the applicable method or evidence changes, emit a new edition rather than replacing the old result.

# Resource safety

Safe Rust only. Use bounded work buffers, incremental evidence traversal and cancellation checkpoints. Return incomplete with an explicit continuation/remaining member set when resource policy prevents completion; never present a partial pollutant load result as complete. Do not request unrelated records or sensitive details when a scoped reference suffices.

# Errors

Return structured findings for missing pollutant load evidence, incompatible quantity or scope, invalid revision, unsupported methodology, and incomplete work. Distinguish an absent input from an explicitly invalid or zero result; surface unresolved references rather than manufacturing defaults. Findings retain the offending record and field identity without unnecessary sensitive values.

# Serialization

Persist a versioned typed representation for pollutant load: pollutant identity, measured mass or method-derived load, interval, medium and uncertainty; include provenance and disposition. Preserve exact numerical strings/authoritative numeric representations and unit identity without lossy floating-point or arbitrary rounding. Unknown versions and extensions are explicitly unsupported or preserved as opaque, never silently interpreted.

# Testing

Proposed fixture E139-6505 (NotRun): compare same concentration different flow volume; require distinct or unresolved dispositions as dictated by the invariant: concentration alone not load. For the pollution boundary also verify that concentration result cannot be treated as total pollutant mass. Replay identical inputs in reverse delivery order and require identical canonical outputs with no duplicate effect; verify missing evidence, incompatible scope and cancellation do not report completion. These are acceptance specifications, not executed tests.
