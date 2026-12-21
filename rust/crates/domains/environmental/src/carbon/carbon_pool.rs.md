# Ownership

This file owns the carbon pool carbon pool record within carbon stock and flow evidence. Input contract: pool identity, physical stock dimension, boundary, date and observation method. Return a typed carbon pool record/result with its input revision references, applicability and evidence disposition; the meaning of this record is local to the named environmental module.

Master placement: `ENVIRONMENTAL-DESIGN.md`, line 849, `rust/crates/domains/environmental/src/carbon/carbon_pool.rs` (planned source).

# Does not own

This file does not own external authority, legal determinations, scientific model implementation, unit arithmetic, identity generation, money representation, financial recognition, journal mutation, settlement or permission decisions. Common supplies typed primitives, authoritative reference systems and reusable mathematical functions; other specialist domains retain their respective results.

# Invariants

- For carbon pool: stock distinguished from flow; pool identity persists across measurements.
- Stock, removals, releases, avoided emissions and permanence evidence remain separate; a reduction from baseline does not itself prove physical removal.
- The input and output retain Environmental record identity, Book/organisation scope, observation/effective time, source lineage and method revision where applicable. Missing, invalid, provisional and observed zero are not interchangeable.
- Corrected evidence supersedes a specific prior revision without rewriting past observations or issued outputs.

# Integration

```text
carbon pool observations and removal/release records
    ↓
carbon pool (carbon pool record)
    ↓
carbon balance and project evidence
```

Pass pool identity, physical stock dimension, boundary, date and observation method with explicit completeness and applicability. Emit evidence or a proposed result only, never an implicit external state transition.

# Scalability

No semantic limit is imposed on carbon pool records or their referenced evidence. Stream by scope and stable identity; partition by period or subject only where doing so preserves the carbon pool record invariants. Execution budgets and continuation are explicit rather than a fixed business limit.

# Determinism

Pin input identities and versions, declared method and applicable reference versions. Canonically order by scope, time, source identity and revision, never arrival order. For carbon pool, stock distinguished from flow; pool identity persists across measurements. If the applicable method or evidence changes, emit a new edition rather than replacing the old result.

# Resource safety

Safe Rust only. Use bounded work buffers, incremental evidence traversal and cancellation checkpoints. Return incomplete with an explicit continuation/remaining member set when resource policy prevents completion; never present a partial carbon pool result as complete. Do not request unrelated records or sensitive details when a scoped reference suffices.

# Errors

Return structured findings for missing carbon pool evidence, incompatible quantity or scope, invalid revision, unsupported methodology, and incomplete work. Distinguish an absent input from an explicitly invalid or zero result; surface unresolved references rather than manufacturing defaults. Findings retain the offending record and field identity without unnecessary sensitive values.

# Serialization

Persist a versioned typed representation for carbon pool: pool identity, physical stock dimension, boundary, date and observation method; include provenance and disposition. Preserve exact numerical strings/authoritative numeric representations and unit identity without lossy floating-point or arbitrary rounding. Unknown versions and extensions are explicitly unsupported or preserved as opaque, never silently interpreted.

# Testing

Proposed fixture E139-5579 (NotRun): compare same mass measured at different dates; require distinct or unresolved dispositions as dictated by the invariant: stock distinguished from flow; pool identity persists across measurements. For the carbon boundary also verify that a claimed removal with no stock or measurement evidence is incomplete. Replay identical inputs in reverse delivery order and require identical canonical outputs with no duplicate effect; verify missing evidence, incompatible scope and cancellation do not report completion. These are acceptance specifications, not executed tests.
