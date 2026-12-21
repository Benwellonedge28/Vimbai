# Ownership

This file owns the history / stock movements physical stock movement history within physical and ecological resource position. Input contract: resource ID, opening movement references, exact typed quantity, direction and event identity. Return a typed stock movements record/result with its input revision references, applicability and evidence disposition; the meaning of this record is local to the named environmental module.

Master placement: `ENVIRONMENTAL-DESIGN.md`, line 505, `rust/crates/domains/environmental/src/resources/history/stock_movements.rs` (planned source).

# Does not own

This file does not own external authority, legal determinations, scientific model implementation, unit arithmetic, identity generation, money representation, financial recognition, journal mutation, settlement or permission decisions. Common supplies typed primitives, authoritative reference systems and reusable mathematical functions; other specialist domains retain their respective results.

# Invariants

- For history / stock movements: duplicate movement counted at most once; no financial posting.
- Physical stock and condition retain separate dimensions; opening stock plus classified additions less reductions reconciles to closing stock, with disclosed tolerance; no ownership inferred.
- The input and output retain Environmental record identity, Book/organisation scope, observation/effective time, source lineage and method revision where applicable. Missing, invalid, provisional and observed zero are not interchangeable.
- Corrected evidence supersedes a specific prior revision without rewriting past observations or issued outputs.

# Integration

```text
versioned resource observations and stock movements
    ↓
history / stock movements (physical stock movement history)
    ↓
resource balance and natural-capital accounts
```

Pass resource ID, opening movement references, exact typed quantity, direction and event identity with explicit completeness and applicability. Emit evidence or a proposed result only, never an implicit external state transition.

# Scalability

No semantic limit is imposed on stock movements records or their referenced evidence. Stream by scope and stable identity; partition by period or subject only where doing so preserves the physical stock movement history invariants. Execution budgets and continuation are explicit rather than a fixed business limit.

# Determinism

Pin input identities and versions, declared method and applicable reference versions. Canonically order by scope, time, source identity and revision, never arrival order. For history / stock movements, duplicate movement counted at most once; no financial posting. If the applicable method or evidence changes, emit a new edition rather than replacing the old result.

# Resource safety

Safe Rust only. Use bounded work buffers, incremental evidence traversal and cancellation checkpoints. Return incomplete with an explicit continuation/remaining member set when resource policy prevents completion; never present a partial stock movements result as complete. Do not request unrelated records or sensitive details when a scoped reference suffices.

# Errors

Return structured findings for missing stock movements evidence, incompatible quantity or scope, invalid revision, unsupported methodology, and incomplete work. Distinguish an absent input from an explicitly invalid or zero result; surface unresolved references rather than manufacturing defaults. Findings retain the offending record and field identity without unnecessary sensitive values.

# Serialization

Persist a versioned typed representation for history / stock movements: resource ID, opening movement references, exact typed quantity, direction and event identity; include provenance and disposition. Preserve exact numerical strings/authoritative numeric representations and unit identity without lossy floating-point or arbitrary rounding. Unknown versions and extensions are explicitly unsupported or preserved as opaque, never silently interpreted.

# Testing

Proposed fixture E139-6655 (NotRun): compare same movement replayed twice; require distinct or unresolved dispositions as dictated by the invariant: duplicate movement counted at most once; no financial posting. For the resources boundary also verify that same physical stock with differing quality must remain two different condition records. Replay identical inputs in reverse delivery order and require identical canonical outputs with no duplicate effect; verify missing evidence, incompatible scope and cancellation do not report completion. These are acceptance specifications, not executed tests.
