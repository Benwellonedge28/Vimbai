# Ownership

This file owns the offline environmental survey offline provisional evidence within offline environmental record metadata. Input contract: original local offline environmental survey record ID, scope/time, source observation revision and supplied owner outcome. Return a typed offline environmental survey record/result with its input revision references, applicability and evidence disposition; the meaning of this record is local to the named environmental module.

Master placement: `ENVIRONMENTAL-DESIGN.md`, line 3205, `rust/crates/domains/environmental/src/offline/offline_environmental_survey.rs` (planned source).

# Does not own

This file does not own external authority, legal determinations, scientific model implementation, unit arithmetic, identity generation, money representation, financial recognition, journal mutation, settlement or permission decisions. Common supplies typed primitives, authoritative reference systems and reusable mathematical functions; other specialist domains retain their respective results.

# Invariants

- For offline environmental survey: local saved record remains provisional until owner-confirmed disposition; no permission determination, execution or external connection.
- Local provisional evidence and owner-confirmed decision remain distinct; no actual permissions or syncing.
- The input and output retain Environmental record identity, Book/organisation scope, observation/effective time, source lineage and method revision where applicable. Missing, invalid, provisional and observed zero are not interchangeable.
- Corrected evidence supersedes a specific prior revision without rewriting past observations or issued outputs.

# Integration

```text
local observations and external supplied result
    ↓
offline environmental survey (offline provisional evidence)
    ↓
synchronisation review
```

Pass original local offline environmental survey record ID, scope/time, source observation revision and supplied owner outcome with explicit completeness and applicability. Emit evidence or a proposed result only, never an implicit external state transition.

# Scalability

No semantic limit is imposed on offline environmental survey records or their referenced evidence. Stream by scope and stable identity; partition by period or subject only where doing so preserves the offline provisional evidence invariants. Execution budgets and continuation are explicit rather than a fixed business limit.

# Determinism

Pin input identities and versions, declared method and applicable reference versions. Canonically order by scope, time, source identity and revision, never arrival order. For offline environmental survey, local saved record remains provisional until owner-confirmed disposition; no permission determination, execution or external connection. If the applicable method or evidence changes, emit a new edition rather than replacing the old result.

# Resource safety

Safe Rust only. Use bounded work buffers, incremental evidence traversal and cancellation checkpoints. Return incomplete with an explicit continuation/remaining member set when resource policy prevents completion; never present a partial offline environmental survey result as complete. Do not request unrelated records or sensitive details when a scoped reference suffices.

# Errors

Return structured findings for missing offline environmental survey evidence, incompatible quantity or scope, invalid revision, unsupported methodology, and incomplete work. Distinguish an absent input from an explicitly invalid or zero result; surface unresolved references rather than manufacturing defaults. Findings retain the offending record and field identity without unnecessary sensitive values.

# Serialization

Persist a versioned typed representation for offline environmental survey: original local offline environmental survey record ID, scope/time, source observation revision and supplied owner outcome; include provenance and disposition. Preserve exact numerical strings/authoritative numeric representations and unit identity without lossy floating-point or arbitrary rounding. Unknown versions and extensions are explicitly unsupported or preserved as opaque, never silently interpreted.

# Testing

Proposed fixture E140-6457 (NotRun): compare local record with external result unavailable stays provisional; require distinct or unresolved dispositions as dictated by the invariant: local saved record remains provisional until owner-confirmed disposition; no permission determination, execution or external connection. For the offline boundary also verify that record captured locally with unavailable remote result remains provisional. Replay identical inputs in reverse delivery order and require identical canonical outputs with no duplicate effect; verify missing evidence, incompatible scope and cancellation do not report completion. These are acceptance specifications, not executed tests.
