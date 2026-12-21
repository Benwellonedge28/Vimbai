# Ownership

This file owns the time series query contract read-side query evidence contract within environmental read-side storage evidence. Input contract: canonical externally supplied time series query contract metadata, original query ID, scope/cutoff, record revisions and completeness. Return a typed time series query contract record/result with its input revision references, applicability and evidence disposition; the meaning of this record is local to the named environmental module.

Master placement: `ENVIRONMENTAL-DESIGN.md`, line 3152, `rust/crates/domains/environmental/src/persistence/time_series_query_contract.rs` (planned source).

# Does not own

This file does not own external authority, legal determinations, scientific model implementation, unit arithmetic, identity generation, money representation, financial recognition, journal mutation, settlement or permission decisions. Common supplies typed primitives, authoritative reference systems and reusable mathematical functions; other specialist domains retain their respective results.

# Invariants

- For time series query contract: Database owns transaction, query algorithms and writes; no inferred durability from read receipt.
- Database owns durable mutation, queries and transaction mechanism; Environmental reads typed records and outcome labels.
- The input and output retain Environmental record identity, Book/organisation scope, observation/effective time, source lineage and method revision where applicable. Missing, invalid, provisional and observed zero are not interchangeable.
- Corrected evidence supersedes a specific prior revision without rewriting past observations or issued outputs.

# Integration

```text
database owner result and versioned record references
    ↓
time series query contract (read-side query evidence contract)
    ↓
environmental query and verification
```

Pass canonical externally supplied time series query contract metadata, original query ID, scope/cutoff, record revisions and completeness with explicit completeness and applicability. Emit evidence or a proposed result only, never an implicit external state transition.

# Scalability

No semantic limit is imposed on time series query contract records or their referenced evidence. Stream by scope and stable identity; partition by period or subject only where doing so preserves the read-side query evidence contract invariants. Execution budgets and continuation are explicit rather than a fixed business limit.

# Determinism

Pin input identities and versions, declared method and applicable reference versions. Canonically order by scope, time, source identity and revision, never arrival order. For time series query contract, Database owns transaction, query algorithms and writes; no inferred durability from read receipt. If the applicable method or evidence changes, emit a new edition rather than replacing the old result.

# Resource safety

Safe Rust only. Use bounded work buffers, incremental evidence traversal and cancellation checkpoints. Return incomplete with an explicit continuation/remaining member set when resource policy prevents completion; never present a partial time series query contract result as complete. Do not request unrelated records or sensitive details when a scoped reference suffices.

# Errors

Return structured findings for missing time series query contract evidence, incompatible quantity or scope, invalid revision, unsupported methodology, and incomplete work. Distinguish an absent input from an explicitly invalid or zero result; surface unresolved references rather than manufacturing defaults. Findings retain the offending record and field identity without unnecessary sensitive values.

# Serialization

Persist a versioned typed representation for time series query contract: canonical externally supplied time series query contract metadata, original query ID, scope/cutoff, record revisions and completeness; include provenance and disposition. Preserve exact numerical strings/authoritative numeric representations and unit identity without lossy floating-point or arbitrary rounding. Unknown versions and extensions are explicitly unsupported or preserved as opaque, never silently interpreted.

# Testing

Proposed fixture E140-6494 (NotRun): compare partially returned query cannot be described as complete; require distinct or unresolved dispositions as dictated by the invariant: Database owns transaction, query algorithms and writes; no inferred durability from read receipt. For the persistence boundary also verify that received-only result not committed. Replay identical inputs in reverse delivery order and require identical canonical outputs with no duplicate effect; verify missing evidence, incompatible scope and cancellation do not report completion. These are acceptance specifications, not executed tests.
