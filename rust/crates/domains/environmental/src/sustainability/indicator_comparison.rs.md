# Ownership

This file owns the indicator comparison comparison evidence within environmental indicator and reported performance. Input contract: two versioned inputs, shared scope and unit, comparison method and limitations. Return a typed indicator comparison record/result with its input revision references, applicability and evidence disposition; the meaning of this record is local to the named environmental module.

Master placement: `ENVIRONMENTAL-DESIGN.md`, line 2085, `rust/crates/domains/environmental/src/sustainability/indicator_comparison.rs` (planned source).

# Does not own

This file does not own external authority, legal determinations, scientific model implementation, unit arithmetic, identity generation, money representation, financial recognition, journal mutation, settlement or permission decisions. Common supplies typed primitives, authoritative reference systems and reusable mathematical functions; other specialist domains retain their respective results.

# Invariants

- For indicator comparison: noncomparable records stay unresolved.
- Metric direction, weight, threshold and target edition explicit; missing observation is unassessed, not zero; no universal lower-is-better rule.
- The input and output retain Environmental record identity, Book/organisation scope, observation/effective time, source lineage and method revision where applicable. Missing, invalid, provisional and observed zero are not interchangeable.
- Corrected evidence supersedes a specific prior revision without rewriting past observations or issued outputs.

# Integration

```text
indicator observations, methodology and scope
    ↓
indicator comparison (comparison evidence)
    ↓
sustainability report inputs
```

Pass two versioned inputs, shared scope and unit, comparison method and limitations with explicit completeness and applicability. Emit evidence or a proposed result only, never an implicit external state transition.

# Scalability

No semantic limit is imposed on indicator comparison records or their referenced evidence. Stream by scope and stable identity; partition by period or subject only where doing so preserves the comparison evidence invariants. Execution budgets and continuation are explicit rather than a fixed business limit.

# Determinism

Pin input identities and versions, declared method and applicable reference versions. Canonically order by scope, time, source identity and revision, never arrival order. For indicator comparison, noncomparable records stay unresolved. If the applicable method or evidence changes, emit a new edition rather than replacing the old result.

# Resource safety

Safe Rust only. Use bounded work buffers, incremental evidence traversal and cancellation checkpoints. Return incomplete with an explicit continuation/remaining member set when resource policy prevents completion; never present a partial indicator comparison result as complete. Do not request unrelated records or sensitive details when a scoped reference suffices.

# Errors

Return structured findings for missing indicator comparison evidence, incompatible quantity or scope, invalid revision, unsupported methodology, and incomplete work. Distinguish an absent input from an explicitly invalid or zero result; surface unresolved references rather than manufacturing defaults. Findings retain the offending record and field identity without unnecessary sensitive values.

# Serialization

Persist a versioned typed representation for indicator comparison: two versioned inputs, shared scope and unit, comparison method and limitations; include provenance and disposition. Preserve exact numerical strings/authoritative numeric representations and unit identity without lossy floating-point or arbitrary rounding. Unknown versions and extensions are explicitly unsupported or preserved as opaque, never silently interpreted.

# Testing

Proposed fixture E138-6795 (NotRun): compare equal numbers under incompatible bases; require distinct or unresolved dispositions as dictated by the invariant: noncomparable records stay unresolved. For the sustainability boundary also verify that higher renewable share and lower emissions may both represent improvement. Replay identical inputs in reverse delivery order and require identical canonical outputs with no duplicate effect; verify missing evidence, incompatible scope and cancellation do not report completion. These are acceptance specifications, not executed tests.
