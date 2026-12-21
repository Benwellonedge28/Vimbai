# Ownership

This file owns the inventory / material input material inventory input within product lifecycle evidence and scoped impact inputs. Input contract: material identity, quantity/unit, stage, functional unit and source. Return a typed material input record/result with its input revision references, applicability and evidence disposition; the meaning of this record is local to the named environmental module.

Master placement: `ENVIRONMENTAL-DESIGN.md`, line 1965, `rust/crates/domains/environmental/src/lifecycle_assessment/inventory/material_input.rs` (planned source).

# Does not own

This file does not own external authority, legal determinations, scientific model implementation, unit arithmetic, identity generation, money representation, financial recognition, journal mutation, settlement or permission decisions. Common supplies typed primitives, authoritative reference systems and reusable mathematical functions; other specialist domains retain their respective results.

# Invariants

- For inventory / material input: physical input not monetary cost.
- Functional unit, system boundary, allocation basis, stage and methodology version are pinned; excluded stages remain disclosed.
- The input and output retain Environmental record identity, Book/organisation scope, observation/effective time, source lineage and method revision where applicable. Missing, invalid, provisional and observed zero are not interchangeable.
- Corrected evidence supersedes a specific prior revision without rewriting past observations or issued outputs.

# Integration

```text
functional unit, product-stage inventory and methodology
    ↓
inventory / material input (material inventory input)
    ↓
lifecycle assessment and reports
```

Pass material identity, quantity/unit, stage, functional unit and source with explicit completeness and applicability. Emit evidence or a proposed result only, never an implicit external state transition.

# Scalability

No semantic limit is imposed on material input records or their referenced evidence. Stream by scope and stable identity; partition by period or subject only where doing so preserves the material inventory input invariants. Execution budgets and continuation are explicit rather than a fixed business limit.

# Determinism

Pin input identities and versions, declared method and applicable reference versions. Canonically order by scope, time, source identity and revision, never arrival order. For inventory / material input, physical input not monetary cost. If the applicable method or evidence changes, emit a new edition rather than replacing the old result.

# Resource safety

Safe Rust only. Use bounded work buffers, incremental evidence traversal and cancellation checkpoints. Return incomplete with an explicit continuation/remaining member set when resource policy prevents completion; never present a partial material input result as complete. Do not request unrelated records or sensitive details when a scoped reference suffices.

# Errors

Return structured findings for missing material input evidence, incompatible quantity or scope, invalid revision, unsupported methodology, and incomplete work. Distinguish an absent input from an explicitly invalid or zero result; surface unresolved references rather than manufacturing defaults. Findings retain the offending record and field identity without unnecessary sensitive values.

# Serialization

Persist a versioned typed representation for inventory / material input: material identity, quantity/unit, stage, functional unit and source; include provenance and disposition. Preserve exact numerical strings/authoritative numeric representations and unit identity without lossy floating-point or arbitrary rounding. Unknown versions and extensions are explicitly unsupported or preserved as opaque, never silently interpreted.

# Testing

Proposed fixture E139-6277 (NotRun): compare same quantity different material; require distinct or unresolved dispositions as dictated by the invariant: physical input not monetary cost. For the lifecycle assessment boundary also verify that results per item and per kilogram are not silently comparable. Replay identical inputs in reverse delivery order and require identical canonical outputs with no duplicate effect; verify missing evidence, incompatible scope and cancellation do not report completion. These are acceptance specifications, not executed tests.
