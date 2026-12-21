# Ownership

This file owns the environmental project approval external workflow status reference within environmental workflow review evidence. Input contract: original environmental subject, reviewed edition, external Workflow request/result reference, scope/time and supplied environmental project approval disposition. Return a typed environmental project approval record/result with its input revision references, applicability and evidence disposition; the meaning of this record is local to the named environmental module.

Master placement: `ENVIRONMENTAL-DESIGN.md`, line 3070, `rust/crates/domains/environmental/src/workflows/environmental_project_approval.rs` (planned source).

# Does not own

This file does not own external authority, legal determinations, scientific model implementation, unit arithmetic, identity generation, money representation, financial recognition, journal mutation, settlement or permission decisions. Common supplies typed primitives, authoritative reference systems and reusable mathematical functions; other specialist domains retain their respective results.

# Invariants

- For environmental project approval: no actual approval, permission, lifecycle effect or workflow execution; request distinct from outcome.
- Workflow and Security own execution and permission decisions; no actual approvals or actions.
- The input and output retain Environmental record identity, Book/organisation scope, observation/effective time, source lineage and method revision where applicable. Missing, invalid, provisional and observed zero are not interchangeable.
- Corrected evidence supersedes a specific prior revision without rewriting past observations or issued outputs.

# Integration

```text
external Workflow result references and environmental record versions
    ↓
environmental project approval (external workflow status reference)
    ↓
environmental review/status projection
```

Pass original environmental subject, reviewed edition, external Workflow request/result reference, scope/time and supplied environmental project approval disposition with explicit completeness and applicability. Emit evidence or a proposed result only, never an implicit external state transition.

# Scalability

No semantic limit is imposed on environmental project approval records or their referenced evidence. Stream by scope and stable identity; partition by period or subject only where doing so preserves the external workflow status reference invariants. Execution budgets and continuation are explicit rather than a fixed business limit.

# Determinism

Pin input identities and versions, declared method and applicable reference versions. Canonically order by scope, time, source identity and revision, never arrival order. For environmental project approval, no actual approval, permission, lifecycle effect or workflow execution; request distinct from outcome. If the applicable method or evidence changes, emit a new edition rather than replacing the old result.

# Resource safety

Safe Rust only. Use bounded work buffers, incremental evidence traversal and cancellation checkpoints. Return incomplete with an explicit continuation/remaining member set when resource policy prevents completion; never present a partial environmental project approval result as complete. Do not request unrelated records or sensitive details when a scoped reference suffices.

# Errors

Return structured findings for missing environmental project approval evidence, incompatible quantity or scope, invalid revision, unsupported methodology, and incomplete work. Distinguish an absent input from an explicitly invalid or zero result; surface unresolved references rather than manufacturing defaults. Findings retain the offending record and field identity without unnecessary sensitive values.

# Serialization

Persist a versioned typed representation for environmental project approval: original environmental subject, reviewed edition, external Workflow request/result reference, scope/time and supplied environmental project approval disposition; include provenance and disposition. Preserve exact numerical strings/authoritative numeric representations and unit identity without lossy floating-point or arbitrary rounding. Unknown versions and extensions are explicitly unsupported or preserved as opaque, never silently interpreted.

# Testing

Proposed fixture E140-6990 (NotRun): compare review requested with no supplied result remains pending; require distinct or unresolved dispositions as dictated by the invariant: no actual approval, permission, lifecycle effect or workflow execution; request distinct from outcome. For the workflows boundary also verify that requested review without result remains pending. Replay identical inputs in reverse delivery order and require identical canonical outputs with no duplicate effect; verify missing evidence, incompatible scope and cancellation do not report completion. These are acceptance specifications, not executed tests.
