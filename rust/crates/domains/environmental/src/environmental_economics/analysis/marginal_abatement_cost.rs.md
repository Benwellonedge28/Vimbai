# Ownership

This file owns the analysis / marginal abatement cost environmental cost input within environmental-economic physical and monetary input references. Input contract: work scope, quantity, valuation/cost reference and assumptions. Return a typed marginal abatement cost record/result with its input revision references, applicability and evidence disposition; the meaning of this record is local to the named environmental module.

Master placement: `ENVIRONMENTAL-DESIGN.md`, line 2207, `rust/crates/domains/environmental/src/environmental_economics/analysis/marginal_abatement_cost.rs` (planned source).

# Does not own

This file does not own external authority, legal determinations, scientific model implementation, unit arithmetic, identity generation, money representation, financial recognition, journal mutation, settlement or permission decisions. Common supplies typed primitives, authoritative reference systems and reusable mathematical functions; other specialist domains retain their respective results.

# Invariants

- For analysis / marginal abatement cost: no monetary obligation inferred solely from physical work.
- Environmental physical quantity and monetary figure retain distinct types; valuation and accounting authority is external.
- The input and output retain Environmental record identity, Book/organisation scope, observation/effective time, source lineage and method revision where applicable. Missing, invalid, provisional and observed zero are not interchangeable.
- Corrected evidence supersedes a specific prior revision without rewriting past observations or issued outputs.

# Integration

```text
resource observations and external domain evidence
    ↓
analysis / marginal abatement cost (environmental cost input)
    ↓
economic reporting and accounting inputs
```

Pass work scope, quantity, valuation/cost reference and assumptions with explicit completeness and applicability. Emit evidence or a proposed result only, never an implicit external state transition.

# Scalability

No semantic limit is imposed on marginal abatement cost records or their referenced evidence. Stream by scope and stable identity; partition by period or subject only where doing so preserves the environmental cost input invariants. Execution budgets and continuation are explicit rather than a fixed business limit.

# Determinism

Pin input identities and versions, declared method and applicable reference versions. Canonically order by scope, time, source identity and revision, never arrival order. For analysis / marginal abatement cost, no monetary obligation inferred solely from physical work. If the applicable method or evidence changes, emit a new edition rather than replacing the old result.

# Resource safety

Safe Rust only. Use bounded work buffers, incremental evidence traversal and cancellation checkpoints. Return incomplete with an explicit continuation/remaining member set when resource policy prevents completion; never present a partial marginal abatement cost result as complete. Do not request unrelated records or sensitive details when a scoped reference suffices.

# Errors

Return structured findings for missing marginal abatement cost evidence, incompatible quantity or scope, invalid revision, unsupported methodology, and incomplete work. Distinguish an absent input from an explicitly invalid or zero result; surface unresolved references rather than manufacturing defaults. Findings retain the offending record and field identity without unnecessary sensitive values.

# Serialization

Persist a versioned typed representation for analysis / marginal abatement cost: work scope, quantity, valuation/cost reference and assumptions; include provenance and disposition. Preserve exact numerical strings/authoritative numeric representations and unit identity without lossy floating-point or arbitrary rounding. Unknown versions and extensions are explicitly unsupported or preserved as opaque, never silently interpreted.

# Testing

Proposed fixture E138-5962 (NotRun): compare same quantities with different cost estimates; require distinct or unresolved dispositions as dictated by the invariant: no monetary obligation inferred solely from physical work. For the environmental economics boundary also verify that equal monetary estimate does not establish equal physical quantity. Replay identical inputs in reverse delivery order and require identical canonical outputs with no duplicate effect; verify missing evidence, incompatible scope and cancellation do not report completion. These are acceptance specifications, not executed tests.
