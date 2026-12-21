# Ownership

This file owns the monitoring / assessment evidence evidence binding within environmental target and progress evidence. Input contract: source identity, exact revision, subject, effective time and evidence status. Return a typed assessment evidence record/result with its input revision references, applicability and evidence disposition; the meaning of this record is local to the named environmental module.

Master placement: `ENVIRONMENTAL-DESIGN.md`, line 2175, `rust/crates/domains/environmental/src/targets/monitoring/assessment_evidence.rs` (planned source).

# Does not own

This file does not own external authority, legal determinations, scientific model implementation, unit arithmetic, identity generation, money representation, financial recognition, journal mutation, settlement or permission decisions. Common supplies typed primitives, authoritative reference systems and reusable mathematical functions; other specialist domains retain their respective results.

# Invariants

- For monitoring / assessment evidence: unverified evidence cannot acquire verified status from label alone.
- Baseline, direction, period, quantity and target revision are explicit; projected outcome is not measured progress.
- The input and output retain Environmental record identity, Book/organisation scope, observation/effective time, source lineage and method revision where applicable. Missing, invalid, provisional and observed zero are not interchangeable.
- Corrected evidence supersedes a specific prior revision without rewriting past observations or issued outputs.

# Integration

```text
target edition, baseline and scoped observations
    ↓
monitoring / assessment evidence (evidence binding)
    ↓
target monitoring and reports
```

Pass source identity, exact revision, subject, effective time and evidence status with explicit completeness and applicability. Emit evidence or a proposed result only, never an implicit external state transition.

# Scalability

No semantic limit is imposed on assessment evidence records or their referenced evidence. Stream by scope and stable identity; partition by period or subject only where doing so preserves the evidence binding invariants. Execution budgets and continuation are explicit rather than a fixed business limit.

# Determinism

Pin input identities and versions, declared method and applicable reference versions. Canonically order by scope, time, source identity and revision, never arrival order. For monitoring / assessment evidence, unverified evidence cannot acquire verified status from label alone. If the applicable method or evidence changes, emit a new edition rather than replacing the old result.

# Resource safety

Safe Rust only. Use bounded work buffers, incremental evidence traversal and cancellation checkpoints. Return incomplete with an explicit continuation/remaining member set when resource policy prevents completion; never present a partial assessment evidence result as complete. Do not request unrelated records or sensitive details when a scoped reference suffices.

# Errors

Return structured findings for missing assessment evidence evidence, incompatible quantity or scope, invalid revision, unsupported methodology, and incomplete work. Distinguish an absent input from an explicitly invalid or zero result; surface unresolved references rather than manufacturing defaults. Findings retain the offending record and field identity without unnecessary sensitive values.

# Serialization

Persist a versioned typed representation for monitoring / assessment evidence: source identity, exact revision, subject, effective time and evidence status; include provenance and disposition. Preserve exact numerical strings/authoritative numeric representations and unit identity without lossy floating-point or arbitrary rounding. Unknown versions and extensions are explicitly unsupported or preserved as opaque, never silently interpreted.

# Testing

Proposed fixture E138-6824 (NotRun): compare same metadata with different source revision; require distinct or unresolved dispositions as dictated by the invariant: unverified evidence cannot acquire verified status from label alone. For the targets boundary also verify that a changed target must not overwrite historical progress evaluation. Replay identical inputs in reverse delivery order and require identical canonical outputs with no duplicate effect; verify missing evidence, incompatible scope and cancellation do not report completion. These are acceptance specifications, not executed tests.
