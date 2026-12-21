# Ownership

This file owns the lifecycle / partial completion externally supplied partial completion status evidence within physical obligation-description evidence. Input contract: original request or record identity, prior/current revision, external partial completion result reference, effective date, scope and completeness. Return a typed partial completion record/result with its input revision references, applicability and evidence disposition; the meaning of this record is local to the named environmental module.

Master placement: `ENVIRONMENTAL-DESIGN.md`, line 1743, `rust/crates/domains/environmental/src/environmental_obligations/lifecycle/partial_completion.rs` (planned source).

# Does not own

This file does not own external authority, legal determinations, scientific model implementation, unit arithmetic, identity generation, money representation, financial recognition, journal mutation, settlement or permission decisions. Common supplies typed primitives, authoritative reference systems and reusable mathematical functions; other specialist domains retain their respective results.

# Invariants

- For lifecycle / partial completion: partial completion request or local label does not establish external completed effect; no execution, authorization, lifecycle mechanism or legal determination is specified.
- Physical work, timing and uncertainty are evidence, not legal determination or Accounting recognition; external outcome stays distinct.
- The input and output retain Environmental record identity, Book/organisation scope, observation/effective time, source lineage and method revision where applicable. Missing, invalid, provisional and observed zero are not interchangeable.
- Corrected evidence supersedes a specific prior revision without rewriting past observations or issued outputs.

# Integration

```text
externally supplied obligation references and environmental work observations
    ↓
lifecycle / partial completion (externally supplied partial completion status evidence)
    ↓
obligation evidence review and external specialist request
```

Pass original request or record identity, prior/current revision, external partial completion result reference, effective date, scope and completeness with explicit completeness and applicability. Emit evidence or a proposed result only, never an implicit external state transition.

# Scalability

No semantic limit is imposed on partial completion records or their referenced evidence. Stream by scope and stable identity; partition by period or subject only where doing so preserves the externally supplied partial completion status evidence invariants. Execution budgets and continuation are explicit rather than a fixed business limit.

# Determinism

Pin input identities and versions, declared method and applicable reference versions. Canonically order by scope, time, source identity and revision, never arrival order. For lifecycle / partial completion, partial completion request or local label does not establish external completed effect; no execution, authorization, lifecycle mechanism or legal determination is specified. If the applicable method or evidence changes, emit a new edition rather than replacing the old result.

# Resource safety

Safe Rust only. Use bounded work buffers, incremental evidence traversal and cancellation checkpoints. Return incomplete with an explicit continuation/remaining member set when resource policy prevents completion; never present a partial partial completion result as complete. Do not request unrelated records or sensitive details when a scoped reference suffices.

# Errors

Return structured findings for missing partial completion evidence, incompatible quantity or scope, invalid revision, unsupported methodology, and incomplete work. Distinguish an absent input from an explicitly invalid or zero result; surface unresolved references rather than manufacturing defaults. Findings retain the offending record and field identity without unnecessary sensitive values.

# Serialization

Persist a versioned typed representation for lifecycle / partial completion: original request or record identity, prior/current revision, external partial completion result reference, effective date, scope and completeness; include provenance and disposition. Preserve exact numerical strings/authoritative numeric representations and unit identity without lossy floating-point or arbitrary rounding. Unknown versions and extensions are explicitly unsupported or preserved as opaque, never silently interpreted.

# Testing

Proposed fixture E140-5996 (NotRun): compare partial completion request supplied without independently confirmed owner result; require distinct or unresolved dispositions as dictated by the invariant: partial completion request or local label does not establish external completed effect; no execution, authorization, lifecycle mechanism or legal determination is specified. For the environmental obligations boundary also verify that completed physical activity without supplied release evidence does not establish discharged obligation. Replay identical inputs in reverse delivery order and require identical canonical outputs with no duplicate effect; verify missing evidence, incompatible scope and cancellation do not report completion. These are acceptance specifications, not executed tests.
