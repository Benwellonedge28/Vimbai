# Ownership

This file owns the consolidation / statistical adjustments consolidation input evidence within regional/national environmental-account inputs. Input contract: statistical adjustments original source member identities, matching boundaries, dimension, period, methodology and supplied reconciliation reference. Return a typed statistical adjustments record/result with its input revision references, applicability and evidence disposition; the meaning of this record is local to the named environmental module.

Master placement: `ENVIRONMENTAL-DESIGN.md`, line 2269, `rust/crates/domains/environmental/src/public_sector/consolidation/statistical_adjustments.rs` (planned source).

# Does not own

This file does not own external authority, legal determinations, scientific model implementation, unit arithmetic, identity generation, money representation, financial recognition, journal mutation, settlement or permission decisions. Common supplies typed primitives, authoritative reference systems and reusable mathematical functions; other specialist domains retain their respective results.

# Invariants

- For consolidation / statistical adjustments: equal aggregate not sufficient; unresolved source IDs and adjustment version remain visible.
- Institutional and spatial boundaries, period and classification release are explicit; interregional transfer must not double count national totals.
- The input and output retain Environmental record identity, Book/organisation scope, observation/effective time, source lineage and method revision where applicable. Missing, invalid, provisional and observed zero are not interchangeable.
- Corrected evidence supersedes a specific prior revision without rewriting past observations or issued outputs.

# Integration

```text
versioned regional observations and boundary definitions
    ↓
consolidation / statistical adjustments (consolidation input evidence)
    ↓
national environmental aggregation
```

Pass statistical adjustments original source member identities, matching boundaries, dimension, period, methodology and supplied reconciliation reference with explicit completeness and applicability. Emit evidence or a proposed result only, never an implicit external state transition.

# Scalability

No semantic limit is imposed on statistical adjustments records or their referenced evidence. Stream by scope and stable identity; partition by period or subject only where doing so preserves the consolidation input evidence invariants. Execution budgets and continuation are explicit rather than a fixed business limit.

# Determinism

Pin input identities and versions, declared method and applicable reference versions. Canonically order by scope, time, source identity and revision, never arrival order. For consolidation / statistical adjustments, equal aggregate not sufficient; unresolved source IDs and adjustment version remain visible. If the applicable method or evidence changes, emit a new edition rather than replacing the old result.

# Resource safety

Safe Rust only. Use bounded work buffers, incremental evidence traversal and cancellation checkpoints. Return incomplete with an explicit continuation/remaining member set when resource policy prevents completion; never present a partial statistical adjustments result as complete. Do not request unrelated records or sensitive details when a scoped reference suffices.

# Errors

Return structured findings for missing statistical adjustments evidence, incompatible quantity or scope, invalid revision, unsupported methodology, and incomplete work. Distinguish an absent input from an explicitly invalid or zero result; surface unresolved references rather than manufacturing defaults. Findings retain the offending record and field identity without unnecessary sensitive values.

# Serialization

Persist a versioned typed representation for consolidation / statistical adjustments: statistical adjustments original source member identities, matching boundaries, dimension, period, methodology and supplied reconciliation reference; include provenance and disposition. Preserve exact numerical strings/authoritative numeric representations and unit identity without lossy floating-point or arbitrary rounding. Unknown versions and extensions are explicitly unsupported or preserved as opaque, never silently interpreted.

# Testing

Proposed fixture E140-6569 (NotRun): compare same transfer reported by two regions; no duplicate contribution; require distinct or unresolved dispositions as dictated by the invariant: equal aggregate not sufficient; unresolved source IDs and adjustment version remain visible. For the public sector boundary also verify that equal cross-region outgoing and incoming references represent one transfer. Replay identical inputs in reverse delivery order and require identical canonical outputs with no duplicate effect; verify missing evidence, incompatible scope and cancellation do not report completion. These are acceptance specifications, not executed tests.
