# Ownership

This file owns the supply chain boundary boundary edition within environmental supply-chain evidence. Input contract: included/excluded subjects, scope, method and effective revision. Return a typed supply chain boundary record/result with its input revision references, applicability and evidence disposition; the meaning of this record is local to the named environmental module.

Master placement: `ENVIRONMENTAL-DESIGN.md`, line 1924, `rust/crates/domains/environmental/src/supply_chain/supply_chain_boundary.rs` (planned source).

# Does not own

This file does not own external authority, legal determinations, scientific model implementation, unit arithmetic, identity generation, money representation, financial recognition, journal mutation, settlement or permission decisions. Common supplies typed primitives, authoritative reference systems and reusable mathematical functions; other specialist domains retain their respective results.

# Invariants

- For supply chain boundary: underlying observations are not rewritten when scope changes.
- Supplier identity, reporting boundary, product basis, period and allocation method are explicit; missing supplier data cannot be zero.
- The input and output retain Environmental record identity, Book/organisation scope, observation/effective time, source lineage and method revision where applicable. Missing, invalid, provisional and observed zero are not interchangeable.
- Corrected evidence supersedes a specific prior revision without rewriting past observations or issued outputs.

# Integration

```text
supplier/product activity and attribution references
    ↓
supply chain boundary (boundary edition)
    ↓
value-chain assessment
```

Pass included/excluded subjects, scope, method and effective revision with explicit completeness and applicability. Emit evidence or a proposed result only, never an implicit external state transition.

# Scalability

No semantic limit is imposed on supply chain boundary records or their referenced evidence. Stream by scope and stable identity; partition by period or subject only where doing so preserves the boundary edition invariants. Execution budgets and continuation are explicit rather than a fixed business limit.

# Determinism

Pin input identities and versions, declared method and applicable reference versions. Canonically order by scope, time, source identity and revision, never arrival order. For supply chain boundary, underlying observations are not rewritten when scope changes. If the applicable method or evidence changes, emit a new edition rather than replacing the old result.

# Resource safety

Safe Rust only. Use bounded work buffers, incremental evidence traversal and cancellation checkpoints. Return incomplete with an explicit continuation/remaining member set when resource policy prevents completion; never present a partial supply chain boundary result as complete. Do not request unrelated records or sensitive details when a scoped reference suffices.

# Errors

Return structured findings for missing supply chain boundary evidence, incompatible quantity or scope, invalid revision, unsupported methodology, and incomplete work. Distinguish an absent input from an explicitly invalid or zero result; surface unresolved references rather than manufacturing defaults. Findings retain the offending record and field identity without unnecessary sensitive values.

# Serialization

Persist a versioned typed representation for supply chain boundary: included/excluded subjects, scope, method and effective revision; include provenance and disposition. Preserve exact numerical strings/authoritative numeric representations and unit identity without lossy floating-point or arbitrary rounding. Unknown versions and extensions are explicitly unsupported or preserved as opaque, never silently interpreted.

# Testing

Proposed fixture E138-6790 (NotRun): compare boundary excludes a previously included facility; require distinct or unresolved dispositions as dictated by the invariant: underlying observations are not rewritten when scope changes. For the supply chain boundary also verify that supplier reported total cannot be counted once for each product. Replay identical inputs in reverse delivery order and require identical canonical outputs with no duplicate effect; verify missing evidence, incompatible scope and cancellation do not report completion. These are acceptance specifications, not executed tests.
