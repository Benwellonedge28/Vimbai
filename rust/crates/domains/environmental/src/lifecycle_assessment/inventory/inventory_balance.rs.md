# Ownership

This file owns the inventory / inventory balance balance reconciliation within product lifecycle evidence and scoped impact inputs. Input contract: opening, classified increases and decreases, closing, tolerance and exception evidence. Return a typed inventory balance record/result with its input revision references, applicability and evidence disposition; the meaning of this record is local to the named environmental module.

Master placement: `ENVIRONMENTAL-DESIGN.md`, line 1970, `rust/crates/domains/environmental/src/lifecycle_assessment/inventory/inventory_balance.rs` (planned source).

# Does not own

This file does not own external authority, legal determinations, scientific model implementation, unit arithmetic, identity generation, money representation, financial recognition, journal mutation, settlement or permission decisions. Common supplies typed primitives, authoritative reference systems and reusable mathematical functions; other specialist domains retain their respective results.

# Invariants

- For inventory / inventory balance: unexplained imbalance is retained rather than patched.
- Functional unit, system boundary, allocation basis, stage and methodology version are pinned; excluded stages remain disclosed.
- The input and output retain Environmental record identity, Book/organisation scope, observation/effective time, source lineage and method revision where applicable. Missing, invalid, provisional and observed zero are not interchangeable.
- Corrected evidence supersedes a specific prior revision without rewriting past observations or issued outputs.

# Integration

```text
functional unit, product-stage inventory and methodology
    ↓
inventory / inventory balance (balance reconciliation)
    ↓
lifecycle assessment and reports
```

Pass opening, classified increases and decreases, closing, tolerance and exception evidence with explicit completeness and applicability. Emit evidence or a proposed result only, never an implicit external state transition.

# Scalability

No semantic limit is imposed on inventory balance records or their referenced evidence. Stream by scope and stable identity; partition by period or subject only where doing so preserves the balance reconciliation invariants. Execution budgets and continuation are explicit rather than a fixed business limit.

# Determinism

Pin input identities and versions, declared method and applicable reference versions. Canonically order by scope, time, source identity and revision, never arrival order. For inventory / inventory balance, unexplained imbalance is retained rather than patched. If the applicable method or evidence changes, emit a new edition rather than replacing the old result.

# Resource safety

Safe Rust only. Use bounded work buffers, incremental evidence traversal and cancellation checkpoints. Return incomplete with an explicit continuation/remaining member set when resource policy prevents completion; never present a partial inventory balance result as complete. Do not request unrelated records or sensitive details when a scoped reference suffices.

# Errors

Return structured findings for missing inventory balance evidence, incompatible quantity or scope, invalid revision, unsupported methodology, and incomplete work. Distinguish an absent input from an explicitly invalid or zero result; surface unresolved references rather than manufacturing defaults. Findings retain the offending record and field identity without unnecessary sensitive values.

# Serialization

Persist a versioned typed representation for inventory / inventory balance: opening, classified increases and decreases, closing, tolerance and exception evidence; include provenance and disposition. Preserve exact numerical strings/authoritative numeric representations and unit identity without lossy floating-point or arbitrary rounding. Unknown versions and extensions are explicitly unsupported or preserved as opaque, never silently interpreted.

# Testing

Proposed fixture E138-6275 (NotRun): compare closing position differs from movement-derived amount; require distinct or unresolved dispositions as dictated by the invariant: unexplained imbalance is retained rather than patched. For the lifecycle assessment boundary also verify that results per item and per kilogram are not silently comparable. Replay identical inputs in reverse delivery order and require identical canonical outputs with no duplicate effect; verify missing evidence, incompatible scope and cancellation do not report completion. These are acceptance specifications, not executed tests.
