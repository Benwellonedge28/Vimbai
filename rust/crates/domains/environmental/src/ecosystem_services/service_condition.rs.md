# Ownership

This file owns the service condition condition assessment within ecological service flow evidence. Input contract: resource identity, baseline reference, dimension, observation and method. Return a typed service condition record/result with its input revision references, applicability and evidence disposition; the meaning of this record is local to the named environmental module.

Master placement: `ENVIRONMENTAL-DESIGN.md`, line 1606, `rust/crates/domains/environmental/src/ecosystem_services/service_condition.rs` (planned source).

# Does not own

This file does not own external authority, legal determinations, scientific model implementation, unit arithmetic, identity generation, money representation, financial recognition, journal mutation, settlement or permission decisions. Common supplies typed primitives, authoritative reference systems and reusable mathematical functions; other specialist domains retain their respective results.

# Invariants

- For service condition: condition is not inferred from stock quantity.
- Service supply, capacity, flow, use and dependency retain distinct measures; beneficiary count is not quantity supplied.
- The input and output retain Environmental record identity, Book/organisation scope, observation/effective time, source lineage and method revision where applicable. Missing, invalid, provisional and observed zero are not interchangeable.
- Corrected evidence supersedes a specific prior revision without rewriting past observations or issued outputs.

# Integration

```text
ecosystem condition and beneficiary observations
    ↓
service condition (condition assessment)
    ↓
physical service accounts and valuation inputs
```

Pass resource identity, baseline reference, dimension, observation and method with explicit completeness and applicability. Emit evidence or a proposed result only, never an implicit external state transition.

# Scalability

No semantic limit is imposed on service condition records or their referenced evidence. Stream by scope and stable identity; partition by period or subject only where doing so preserves the condition assessment invariants. Execution budgets and continuation are explicit rather than a fixed business limit.

# Determinism

Pin input identities and versions, declared method and applicable reference versions. Canonically order by scope, time, source identity and revision, never arrival order. For service condition, condition is not inferred from stock quantity. If the applicable method or evidence changes, emit a new edition rather than replacing the old result.

# Resource safety

Safe Rust only. Use bounded work buffers, incremental evidence traversal and cancellation checkpoints. Return incomplete with an explicit continuation/remaining member set when resource policy prevents completion; never present a partial service condition result as complete. Do not request unrelated records or sensitive details when a scoped reference suffices.

# Errors

Return structured findings for missing service condition evidence, incompatible quantity or scope, invalid revision, unsupported methodology, and incomplete work. Distinguish an absent input from an explicitly invalid or zero result; surface unresolved references rather than manufacturing defaults. Findings retain the offending record and field identity without unnecessary sensitive values.

# Serialization

Persist a versioned typed representation for service condition: resource identity, baseline reference, dimension, observation and method; include provenance and disposition. Preserve exact numerical strings/authoritative numeric representations and unit identity without lossy floating-point or arbitrary rounding. Unknown versions and extensions are explicitly unsupported or preserved as opaque, never silently interpreted.

# Testing

Proposed fixture E138-5834 (NotRun): compare unchanged stock but changed observed condition; require distinct or unresolved dispositions as dictated by the invariant: condition is not inferred from stock quantity. For the ecosystem services boundary also verify that two beneficiaries consuming shared service must not duplicate supply. Replay identical inputs in reverse delivery order and require identical canonical outputs with no duplicate effect; verify missing evidence, incompatible scope and cancellation do not report completion. These are acceptance specifications, not executed tests.
