# Ownership

This file owns the input requirements method input descriptor within environmental methodology application. Input contract: method version, semantic field IDs, expected dimensions and availability status. Return a typed input requirements record/result with its input revision references, applicability and evidence disposition; the meaning of this record is local to the named environmental module.

Master placement: `ENVIRONMENTAL-DESIGN.md`, line 638, `rust/crates/domains/environmental/src/methodologies/input_requirements.rs` (planned source).

# Does not own

This file does not own external authority, legal determinations, scientific model implementation, unit arithmetic, identity generation, money representation, financial recognition, journal mutation, settlement or permission decisions. Common supplies typed primitives, authoritative reference systems and reusable mathematical functions; other specialist domains retain their respective results.

# Invariants

- For input requirements: missing required input not substituted zero.
- Applicability depends on explicit input dimensions, period and version; historical results keep their original methodology and parameters.
- The input and output retain Environmental record identity, Book/organisation scope, observation/effective time, source lineage and method revision where applicable. Missing, invalid, provisional and observed zero are not interchangeable.
- Corrected evidence supersedes a specific prior revision without rewriting past observations or issued outputs.

# Integration

```text
authoritative method metadata and evidence
    ↓
input requirements (method input descriptor)
    ↓
version-pinned calculation requests
```

Pass method version, semantic field IDs, expected dimensions and availability status with explicit completeness and applicability. Emit evidence or a proposed result only, never an implicit external state transition.

# Scalability

No semantic limit is imposed on input requirements records or their referenced evidence. Stream by scope and stable identity; partition by period or subject only where doing so preserves the method input descriptor invariants. Execution budgets and continuation are explicit rather than a fixed business limit.

# Determinism

Pin input identities and versions, declared method and applicable reference versions. Canonically order by scope, time, source identity and revision, never arrival order. For input requirements, missing required input not substituted zero. If the applicable method or evidence changes, emit a new edition rather than replacing the old result.

# Resource safety

Safe Rust only. Use bounded work buffers, incremental evidence traversal and cancellation checkpoints. Return incomplete with an explicit continuation/remaining member set when resource policy prevents completion; never present a partial input requirements result as complete. Do not request unrelated records or sensitive details when a scoped reference suffices.

# Errors

Return structured findings for missing input requirements evidence, incompatible quantity or scope, invalid revision, unsupported methodology, and incomplete work. Distinguish an absent input from an explicitly invalid or zero result; surface unresolved references rather than manufacturing defaults. Findings retain the offending record and field identity without unnecessary sensitive values.

# Serialization

Persist a versioned typed representation for input requirements: method version, semantic field IDs, expected dimensions and availability status; include provenance and disposition. Preserve exact numerical strings/authoritative numeric representations and unit identity without lossy floating-point or arbitrary rounding. Unknown versions and extensions are explicitly unsupported or preserved as opaque, never silently interpreted.

# Testing

Proposed fixture E139-6322 (NotRun): compare required measurement unavailable; require distinct or unresolved dispositions as dictated by the invariant: missing required input not substituted zero. For the methodologies boundary also verify that a revised methodology cannot silently alter an issued edition. Replay identical inputs in reverse delivery order and require identical canonical outputs with no duplicate effect; verify missing evidence, incompatible scope and cancellation do not report completion. These are acceptance specifications, not executed tests.
