# Ownership

This file owns the pollution control cost environmental cost input within environmental evidence handoff to Costing. Input contract: work scope, quantity, valuation/cost reference and assumptions. Return a typed pollution control cost record/result with its input revision references, applicability and evidence disposition; the meaning of this record is local to the named environmental module.

Master placement: `ENVIRONMENTAL-DESIGN.md`, line 2819, `rust/crates/domains/environmental/src/costing_integration/pollution_control_cost.rs` (planned source).

# Does not own

This file does not own external authority, legal determinations, scientific model implementation, unit arithmetic, identity generation, money representation, financial recognition, journal mutation, settlement or permission decisions. Common supplies typed primitives, authoritative reference systems and reusable mathematical functions; other specialist domains retain their respective results.

# Invariants

- For pollution control cost: no monetary obligation inferred solely from physical work.
- Environmental projects explicit physical evidence and stable references only; Costing owns its interpretation, calculation and authoritative result; no journal posting, settlement, permission, valuation or recognition is inferred.
- The input and output retain Environmental record identity, Book/organisation scope, observation/effective time, source lineage and method revision where applicable. Missing, invalid, provisional and observed zero are not interchangeable.
- Corrected evidence supersedes a specific prior revision without rewriting past observations or issued outputs.

# Integration

```text
qualified Environmental evidence and independently supplied owner references
    ↓
pollution control cost (environmental cost input)
    ↓
Costing request or reconciliation review
```

Pass work scope, quantity, valuation/cost reference and assumptions with explicit completeness and applicability. Emit evidence or a proposed result only, never an implicit external state transition.

# Scalability

No semantic limit is imposed on pollution control cost records or their referenced evidence. Stream by scope and stable identity; partition by period or subject only where doing so preserves the environmental cost input invariants. Execution budgets and continuation are explicit rather than a fixed business limit.

# Determinism

Pin input identities and versions, declared method and applicable reference versions. Canonically order by scope, time, source identity and revision, never arrival order. For pollution control cost, no monetary obligation inferred solely from physical work. If the applicable method or evidence changes, emit a new edition rather than replacing the old result.

# Resource safety

Safe Rust only. Use bounded work buffers, incremental evidence traversal and cancellation checkpoints. Return incomplete with an explicit continuation/remaining member set when resource policy prevents completion; never present a partial pollution control cost result as complete. Do not request unrelated records or sensitive details when a scoped reference suffices.

# Errors

Return structured findings for missing pollution control cost evidence, incompatible quantity or scope, invalid revision, unsupported methodology, and incomplete work. Distinguish an absent input from an explicitly invalid or zero result; surface unresolved references rather than manufacturing defaults. Findings retain the offending record and field identity without unnecessary sensitive values.

# Serialization

Persist a versioned typed representation for pollution control cost: work scope, quantity, valuation/cost reference and assumptions; include provenance and disposition. Preserve exact numerical strings/authoritative numeric representations and unit identity without lossy floating-point or arbitrary rounding. Unknown versions and extensions are explicitly unsupported or preserved as opaque, never silently interpreted.

# Testing

Proposed fixture E138-5757 (NotRun): compare same quantities with different cost estimates; require distinct or unresolved dispositions as dictated by the invariant: no monetary obligation inferred solely from physical work. For the costing integration boundary also verify that same environmental quantity with a missing external result must remain a pending handoff. Replay identical inputs in reverse delivery order and require identical canonical outputs with no duplicate effect; verify missing evidence, incompatible scope and cancellation do not report completion. These are acceptance specifications, not executed tests.
