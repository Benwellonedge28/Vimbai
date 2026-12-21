# Ownership

This file owns the scope 1 / fugitive emissions direct source attribution within greenhouse-gas observation and inventory. Input contract: source event, activity basis, operation boundary and classification method. Return a typed fugitive emissions record/result with its input revision references, applicability and evidence disposition; the meaning of this record is local to the named environmental module.

Master placement: `ENVIRONMENTAL-DESIGN.md`, line 688, `rust/crates/domains/environmental/src/emissions/scope_1/fugitive_emissions.rs` (planned source).

# Does not own

This file does not own external authority, legal determinations, scientific model implementation, unit arithmetic, identity generation, money representation, financial recognition, journal mutation, settlement or permission decisions. Common supplies typed primitives, authoritative reference systems and reusable mathematical functions; other specialist domains retain their respective results.

# Invariants

- For scope 1 / fugitive emissions: direct attribution requires declared source and boundary; no reclassification from label alone.
- Gas identity, activity, method, period and inventory boundary are retained separately; equivalent quantities require a versioned factor, never a generic unit conversion.
- The input and output retain Environmental record identity, Book/organisation scope, observation/effective time, source lineage and method revision where applicable. Missing, invalid, provisional and observed zero are not interchangeable.
- Corrected evidence supersedes a specific prior revision without rewriting past observations or issued outputs.

# Integration

```text
qualified activity or measured gas quantity
    ↓
scope 1 / fugitive emissions (direct source attribution)
    ↓
inventory assembly and reporting
```

Pass source event, activity basis, operation boundary and classification method with explicit completeness and applicability. Emit evidence or a proposed result only, never an implicit external state transition.

# Scalability

No semantic limit is imposed on fugitive emissions records or their referenced evidence. Stream by scope and stable identity; partition by period or subject only where doing so preserves the direct source attribution invariants. Execution budgets and continuation are explicit rather than a fixed business limit.

# Determinism

Pin input identities and versions, declared method and applicable reference versions. Canonically order by scope, time, source identity and revision, never arrival order. For scope 1 / fugitive emissions, direct attribution requires declared source and boundary; no reclassification from label alone. If the applicable method or evidence changes, emit a new edition rather than replacing the old result.

# Resource safety

Safe Rust only. Use bounded work buffers, incremental evidence traversal and cancellation checkpoints. Return incomplete with an explicit continuation/remaining member set when resource policy prevents completion; never present a partial fugitive emissions result as complete. Do not request unrelated records or sensitive details when a scoped reference suffices.

# Errors

Return structured findings for missing fugitive emissions evidence, incompatible quantity or scope, invalid revision, unsupported methodology, and incomplete work. Distinguish an absent input from an explicitly invalid or zero result; surface unresolved references rather than manufacturing defaults. Findings retain the offending record and field identity without unnecessary sensitive values.

# Serialization

Persist a versioned typed representation for scope 1 / fugitive emissions: source event, activity basis, operation boundary and classification method; include provenance and disposition. Preserve exact numerical strings/authoritative numeric representations and unit identity without lossy floating-point or arbitrary rounding. Unknown versions and extensions are explicitly unsupported or preserved as opaque, never silently interpreted.

# Testing

Proposed fixture E138-5896 (NotRun): compare same activity reported under two different operational boundaries; require distinct or unresolved dispositions as dictated by the invariant: direct attribution requires declared source and boundary; no reclassification from label alone. For the emissions boundary also verify that same source and period reported twice with same event identity contributes once. Replay identical inputs in reverse delivery order and require identical canonical outputs with no duplicate effect; verify missing evidence, incompatible scope and cancellation do not report completion. These are acceptance specifications, not executed tests.
