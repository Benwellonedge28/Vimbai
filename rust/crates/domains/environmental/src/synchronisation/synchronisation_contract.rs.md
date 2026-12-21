# Ownership

This file owns the synchronisation contract replication result evidence contract within environmental external replication disposition evidence. Input contract: original operation and environmental record identity, source/target revision references, supplied synchronisation contract result and completeness. Return a typed synchronisation contract record/result with its input revision references, applicability and evidence disposition; the meaning of this record is local to the named environmental module.

Master placement: `ENVIRONMENTAL-DESIGN.md`, line 3225, `rust/crates/domains/environmental/src/synchronisation/synchronisation_contract.rs` (planned source).

# Does not own

This file does not own external authority, legal determinations, scientific model implementation, unit arithmetic, identity generation, money representation, financial recognition, journal mutation, settlement or permission decisions. Common supplies typed primitives, authoritative reference systems and reusable mathematical functions; other specialist domains retain their respective results.

# Invariants

- For synchronisation contract: Offline Sync owns merge and delivery; no actual conflict algorithm, authority, state mutation or replay execution.
- Offline Sync owns conflict algorithms; Environmental retains original revision and supplied discrepancy evidence.
- The input and output retain Environmental record identity, Book/organisation scope, observation/effective time, source lineage and method revision where applicable. Missing, invalid, provisional and observed zero are not interchangeable.
- Corrected evidence supersedes a specific prior revision without rewriting past observations or issued outputs.

# Integration

```text
opaque supplied owner conflict or completion references
    ↓
synchronisation contract (replication result evidence contract)
    ↓
environmental reconciliation and reporting
```

Pass original operation and environmental record identity, source/target revision references, supplied synchronisation contract result and completeness with explicit completeness and applicability. Emit evidence or a proposed result only, never an implicit external state transition.

# Scalability

No semantic limit is imposed on synchronisation contract records or their referenced evidence. Stream by scope and stable identity; partition by period or subject only where doing so preserves the replication result evidence contract invariants. Execution budgets and continuation are explicit rather than a fixed business limit.

# Determinism

Pin input identities and versions, declared method and applicable reference versions. Canonically order by scope, time, source identity and revision, never arrival order. For synchronisation contract, Offline Sync owns merge and delivery; no actual conflict algorithm, authority, state mutation or replay execution. If the applicable method or evidence changes, emit a new edition rather than replacing the old result.

# Resource safety

Safe Rust only. Use bounded work buffers, incremental evidence traversal and cancellation checkpoints. Return incomplete with an explicit continuation/remaining member set when resource policy prevents completion; never present a partial synchronisation contract result as complete. Do not request unrelated records or sensitive details when a scoped reference suffices.

# Errors

Return structured findings for missing synchronisation contract evidence, incompatible quantity or scope, invalid revision, unsupported methodology, and incomplete work. Distinguish an absent input from an explicitly invalid or zero result; surface unresolved references rather than manufacturing defaults. Findings retain the offending record and field identity without unnecessary sensitive values.

# Serialization

Persist a versioned typed representation for synchronisation contract: original operation and environmental record identity, source/target revision references, supplied synchronisation contract result and completeness; include provenance and disposition. Preserve exact numerical strings/authoritative numeric representations and unit identity without lossy floating-point or arbitrary rounding. Unknown versions and extensions are explicitly unsupported or preserved as opaque, never silently interpreted.

# Testing

Proposed fixture E140-6822 (NotRun): compare competing revisions not silently accepted; unknown result remains unknown; require distinct or unresolved dispositions as dictated by the invariant: Offline Sync owns merge and delivery; no actual conflict algorithm, authority, state mutation or replay execution. For the synchronisation boundary also verify that competing revisions not silently merged. Replay identical inputs in reverse delivery order and require identical canonical outputs with no duplicate effect; verify missing evidence, incompatible scope and cancellation do not report completion. These are acceptance specifications, not executed tests.
