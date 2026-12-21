# Ownership

This file owns the categories / agricultural waste classification variant within physical waste movements and treatment evidence. Input contract: classification code/version, physical quantity, source event and evidence. Return a typed agricultural record/result with its input revision references, applicability and evidence disposition; the meaning of this record is local to the named environmental module.

Master placement: `ENVIRONMENTAL-DESIGN.md`, line 1401, `rust/crates/domains/environmental/src/waste/categories/agricultural.rs` (planned source).

# Does not own

This file does not own external authority, legal determinations, scientific model implementation, unit arithmetic, identity generation, money representation, financial recognition, journal mutation, settlement or permission decisions. Common supplies typed primitives, authoritative reference systems and reusable mathematical functions; other specialist domains retain their respective results.

# Invariants

- For categories / agricultural: category alone does not establish treatment or disposal status.
- Waste identity, classification, quantity, custody reference, treatment stage and destination remain distinct; transport is not disposal confirmation.
- The input and output retain Environmental record identity, Book/organisation scope, observation/effective time, source lineage and method revision where applicable. Missing, invalid, provisional and observed zero are not interchangeable.
- Corrected evidence supersedes a specific prior revision without rewriting past observations or issued outputs.

# Integration

```text
source, collection and transfer observations
    ↓
categories / agricultural (waste classification variant)
    ↓
waste balance and reconciliation
```

Pass classification code/version, physical quantity, source event and evidence with explicit completeness and applicability. Emit evidence or a proposed result only, never an implicit external state transition.

# Scalability

No semantic limit is imposed on agricultural records or their referenced evidence. Stream by scope and stable identity; partition by period or subject only where doing so preserves the waste classification variant invariants. Execution budgets and continuation are explicit rather than a fixed business limit.

# Determinism

Pin input identities and versions, declared method and applicable reference versions. Canonically order by scope, time, source identity and revision, never arrival order. For categories / agricultural, category alone does not establish treatment or disposal status. If the applicable method or evidence changes, emit a new edition rather than replacing the old result.

# Resource safety

Safe Rust only. Use bounded work buffers, incremental evidence traversal and cancellation checkpoints. Return incomplete with an explicit continuation/remaining member set when resource policy prevents completion; never present a partial agricultural result as complete. Do not request unrelated records or sensitive details when a scoped reference suffices.

# Errors

Return structured findings for missing agricultural evidence, incompatible quantity or scope, invalid revision, unsupported methodology, and incomplete work. Distinguish an absent input from an explicitly invalid or zero result; surface unresolved references rather than manufacturing defaults. Findings retain the offending record and field identity without unnecessary sensitive values.

# Serialization

Persist a versioned typed representation for categories / agricultural: classification code/version, physical quantity, source event and evidence; include provenance and disposition. Preserve exact numerical strings/authoritative numeric representations and unit identity without lossy floating-point or arbitrary rounding. Unknown versions and extensions are explicitly unsupported or preserved as opaque, never silently interpreted.

# Testing

Proposed fixture E138-6913 (NotRun): compare classified waste with unconfirmed treatment; require distinct or unresolved dispositions as dictated by the invariant: category alone does not establish treatment or disposal status. For the waste boundary also verify that transferred waste with no disposal evidence remains unresolved. Replay identical inputs in reverse delivery order and require identical canonical outputs with no duplicate effect; verify missing evidence, incompatible scope and cancellation do not report completion. These are acceptance specifications, not executed tests.
