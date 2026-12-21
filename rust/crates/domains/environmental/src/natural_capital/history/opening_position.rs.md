# Ownership

This file owns the history / opening position position evidence within physical environmental asset position and evidence. Input contract: position identity, cutoff, scope, dimension and source revision. Return a typed opening position record/result with its input revision references, applicability and evidence disposition; the meaning of this record is local to the named environmental module.

Master placement: `ENVIRONMENTAL-DESIGN.md`, line 1547, `rust/crates/domains/environmental/src/natural_capital/history/opening_position.rs` (planned source).

# Does not own

This file does not own external authority, legal determinations, scientific model implementation, unit arithmetic, identity generation, money representation, financial recognition, journal mutation, settlement or permission decisions. Common supplies typed primitives, authoritative reference systems and reusable mathematical functions; other specialist domains retain their respective results.

# Invariants

- For history / opening position: position does not prove an external balance or transaction.
- Physical stocks, flows and ecological condition remain distinct from monetary estimates; account closure reconciles opening and closing position.
- The input and output retain Environmental record identity, Book/organisation scope, observation/effective time, source lineage and method revision where applicable. Missing, invalid, provisional and observed zero are not interchangeable.
- Corrected evidence supersedes a specific prior revision without rewriting past observations or issued outputs.

# Integration

```text
resource and ecosystem stock/flow observations
    ↓
history / opening position (position evidence)
    ↓
physical accounts and valuation request
```

Pass position identity, cutoff, scope, dimension and source revision with explicit completeness and applicability. Emit evidence or a proposed result only, never an implicit external state transition.

# Scalability

No semantic limit is imposed on opening position records or their referenced evidence. Stream by scope and stable identity; partition by period or subject only where doing so preserves the position evidence invariants. Execution budgets and continuation are explicit rather than a fixed business limit.

# Determinism

Pin input identities and versions, declared method and applicable reference versions. Canonically order by scope, time, source identity and revision, never arrival order. For history / opening position, position does not prove an external balance or transaction. If the applicable method or evidence changes, emit a new edition rather than replacing the old result.

# Resource safety

Safe Rust only. Use bounded work buffers, incremental evidence traversal and cancellation checkpoints. Return incomplete with an explicit continuation/remaining member set when resource policy prevents completion; never present a partial opening position result as complete. Do not request unrelated records or sensitive details when a scoped reference suffices.

# Errors

Return structured findings for missing opening position evidence, incompatible quantity or scope, invalid revision, unsupported methodology, and incomplete work. Distinguish an absent input from an explicitly invalid or zero result; surface unresolved references rather than manufacturing defaults. Findings retain the offending record and field identity without unnecessary sensitive values.

# Serialization

Persist a versioned typed representation for history / opening position: position identity, cutoff, scope, dimension and source revision; include provenance and disposition. Preserve exact numerical strings/authoritative numeric representations and unit identity without lossy floating-point or arbitrary rounding. Unknown versions and extensions are explicitly unsupported or preserved as opaque, never silently interpreted.

# Testing

Proposed fixture E138-6400 (NotRun): compare same position quantity at distinct cutoffs; require distinct or unresolved dispositions as dictated by the invariant: position does not prove an external balance or transaction. For the natural capital boundary also verify that an unchanged physical stock can have different monetary valuation references. Replay identical inputs in reverse delivery order and require identical canonical outputs with no duplicate effect; verify missing evidence, incompatible scope and cancellation do not report completion. These are acceptance specifications, not executed tests.
