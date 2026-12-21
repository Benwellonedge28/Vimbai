# Ownership

This file owns the obligation trigger trigger evidence reference within physical obligation-description evidence. Input contract: external source/event reference, date, obligation ID and supplied applicability result. Return a typed obligation trigger record/result with its input revision references, applicability and evidence disposition; the meaning of this record is local to the named environmental module.

Master placement: `ENVIRONMENTAL-DESIGN.md`, line 1707, `rust/crates/domains/environmental/src/environmental_obligations/obligation_trigger.rs` (planned source).

# Does not own

This file does not own external authority, legal determinations, scientific model implementation, unit arithmetic, identity generation, money representation, financial recognition, journal mutation, settlement or permission decisions. Common supplies typed primitives, authoritative reference systems and reusable mathematical functions; other specialist domains retain their respective results.

# Invariants

- For obligation trigger: observed event alone not legal obligation determination.
- Physical work, timing and uncertainty are evidence, not legal determination or Accounting recognition; external outcome stays distinct.
- The input and output retain Environmental record identity, Book/organisation scope, observation/effective time, source lineage and method revision where applicable. Missing, invalid, provisional and observed zero are not interchangeable.
- Corrected evidence supersedes a specific prior revision without rewriting past observations or issued outputs.

# Integration

```text
externally supplied obligation references and environmental work observations
    ↓
obligation trigger (trigger evidence reference)
    ↓
obligation evidence review and external specialist request
```

Pass external source/event reference, date, obligation ID and supplied applicability result with explicit completeness and applicability. Emit evidence or a proposed result only, never an implicit external state transition.

# Scalability

No semantic limit is imposed on obligation trigger records or their referenced evidence. Stream by scope and stable identity; partition by period or subject only where doing so preserves the trigger evidence reference invariants. Execution budgets and continuation are explicit rather than a fixed business limit.

# Determinism

Pin input identities and versions, declared method and applicable reference versions. Canonically order by scope, time, source identity and revision, never arrival order. For obligation trigger, observed event alone not legal obligation determination. If the applicable method or evidence changes, emit a new edition rather than replacing the old result.

# Resource safety

Safe Rust only. Use bounded work buffers, incremental evidence traversal and cancellation checkpoints. Return incomplete with an explicit continuation/remaining member set when resource policy prevents completion; never present a partial obligation trigger result as complete. Do not request unrelated records or sensitive details when a scoped reference suffices.

# Errors

Return structured findings for missing obligation trigger evidence, incompatible quantity or scope, invalid revision, unsupported methodology, and incomplete work. Distinguish an absent input from an explicitly invalid or zero result; surface unresolved references rather than manufacturing defaults. Findings retain the offending record and field identity without unnecessary sensitive values.

# Serialization

Persist a versioned typed representation for obligation trigger: external source/event reference, date, obligation ID and supplied applicability result; include provenance and disposition. Preserve exact numerical strings/authoritative numeric representations and unit identity without lossy floating-point or arbitrary rounding. Unknown versions and extensions are explicitly unsupported or preserved as opaque, never silently interpreted.

# Testing

Proposed fixture E140-6006 (NotRun): compare event observed without supplied applicability evidence; require distinct or unresolved dispositions as dictated by the invariant: observed event alone not legal obligation determination. For the environmental obligations boundary also verify that completed physical activity without supplied release evidence does not establish discharged obligation. Replay identical inputs in reverse delivery order and require identical canonical outputs with no duplicate effect; verify missing evidence, incompatible scope and cancellation do not report completion. These are acceptance specifications, not executed tests.
