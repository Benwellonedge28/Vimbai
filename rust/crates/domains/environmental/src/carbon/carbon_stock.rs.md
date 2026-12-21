# Ownership

This file owns the carbon stock stock position within carbon stock and flow evidence. Input contract: as-of time, scope, resource identity, dimension, quantity and provenance. Return a typed carbon stock record/result with its input revision references, applicability and evidence disposition; the meaning of this record is local to the named environmental module.

Master placement: `ENVIRONMENTAL-DESIGN.md`, line 847, `rust/crates/domains/environmental/src/carbon/carbon_stock.rs` (planned source).

# Does not own

This file does not own external authority, legal determinations, scientific model implementation, unit arithmetic, identity generation, money representation, financial recognition, journal mutation, settlement or permission decisions. Common supplies typed primitives, authoritative reference systems and reusable mathematical functions; other specialist domains retain their respective results.

# Invariants

- For carbon stock: position is not a period flow.
- Stock, removals, releases, avoided emissions and permanence evidence remain separate; a reduction from baseline does not itself prove physical removal.
- The input and output retain Environmental record identity, Book/organisation scope, observation/effective time, source lineage and method revision where applicable. Missing, invalid, provisional and observed zero are not interchangeable.
- Corrected evidence supersedes a specific prior revision without rewriting past observations or issued outputs.

# Integration

```text
carbon pool observations and removal/release records
    ↓
carbon stock (stock position)
    ↓
carbon balance and project evidence
```

Pass as-of time, scope, resource identity, dimension, quantity and provenance with explicit completeness and applicability. Emit evidence or a proposed result only, never an implicit external state transition.

# Scalability

No semantic limit is imposed on carbon stock records or their referenced evidence. Stream by scope and stable identity; partition by period or subject only where doing so preserves the stock position invariants. Execution budgets and continuation are explicit rather than a fixed business limit.

# Determinism

Pin input identities and versions, declared method and applicable reference versions. Canonically order by scope, time, source identity and revision, never arrival order. For carbon stock, position is not a period flow. If the applicable method or evidence changes, emit a new edition rather than replacing the old result.

# Resource safety

Safe Rust only. Use bounded work buffers, incremental evidence traversal and cancellation checkpoints. Return incomplete with an explicit continuation/remaining member set when resource policy prevents completion; never present a partial carbon stock result as complete. Do not request unrelated records or sensitive details when a scoped reference suffices.

# Errors

Return structured findings for missing carbon stock evidence, incompatible quantity or scope, invalid revision, unsupported methodology, and incomplete work. Distinguish an absent input from an explicitly invalid or zero result; surface unresolved references rather than manufacturing defaults. Findings retain the offending record and field identity without unnecessary sensitive values.

# Serialization

Persist a versioned typed representation for carbon stock: as-of time, scope, resource identity, dimension, quantity and provenance; include provenance and disposition. Preserve exact numerical strings/authoritative numeric representations and unit identity without lossy floating-point or arbitrary rounding. Unknown versions and extensions are explicitly unsupported or preserved as opaque, never silently interpreted.

# Testing

Proposed fixture E138-5582 (NotRun): compare same quantity at distinct as-of dates; require distinct or unresolved dispositions as dictated by the invariant: position is not a period flow. For the carbon boundary also verify that a claimed removal with no stock or measurement evidence is incomplete. Replay identical inputs in reverse delivery order and require identical canonical outputs with no duplicate effect; verify missing evidence, incompatible scope and cancellation do not report completion. These are acceptance specifications, not executed tests.
