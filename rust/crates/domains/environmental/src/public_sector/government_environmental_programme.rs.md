# Ownership

This file owns the government environmental programme public sector environmental record projection within regional/national environmental-account inputs. Input contract: government environmental programme identity and edition, institutional/spatial boundary, period, measured member evidence, unit and completeness. Return a typed government environmental programme record/result with its input revision references, applicability and evidence disposition; the meaning of this record is local to the named environmental module.

Master placement: `ENVIRONMENTAL-DESIGN.md`, line 2235, `rust/crates/domains/environmental/src/public_sector/government_environmental_programme.rs` (planned source).

# Does not own

This file does not own external authority, legal determinations, scientific model implementation, unit arithmetic, identity generation, money representation, financial recognition, journal mutation, settlement or permission decisions. Common supplies typed primitives, authoritative reference systems and reusable mathematical functions; other specialist domains retain their respective results.

# Invariants

- For government environmental programme: account/programme descriptor not financial authority or legal decision; avoid duplicate cross-region member contribution.
- Institutional and spatial boundaries, period and classification release are explicit; interregional transfer must not double count national totals.
- The input and output retain Environmental record identity, Book/organisation scope, observation/effective time, source lineage and method revision where applicable. Missing, invalid, provisional and observed zero are not interchangeable.
- Corrected evidence supersedes a specific prior revision without rewriting past observations or issued outputs.

# Integration

```text
versioned regional observations and boundary definitions
    ↓
government environmental programme (public sector environmental record projection)
    ↓
national environmental aggregation
```

Pass government environmental programme identity and edition, institutional/spatial boundary, period, measured member evidence, unit and completeness with explicit completeness and applicability. Emit evidence or a proposed result only, never an implicit external state transition.

# Scalability

No semantic limit is imposed on government environmental programme records or their referenced evidence. Stream by scope and stable identity; partition by period or subject only where doing so preserves the public sector environmental record projection invariants. Execution budgets and continuation are explicit rather than a fixed business limit.

# Determinism

Pin input identities and versions, declared method and applicable reference versions. Canonically order by scope, time, source identity and revision, never arrival order. For government environmental programme, account/programme descriptor not financial authority or legal decision; avoid duplicate cross-region member contribution. If the applicable method or evidence changes, emit a new edition rather than replacing the old result.

# Resource safety

Safe Rust only. Use bounded work buffers, incremental evidence traversal and cancellation checkpoints. Return incomplete with an explicit continuation/remaining member set when resource policy prevents completion; never present a partial government environmental programme result as complete. Do not request unrelated records or sensitive details when a scoped reference suffices.

# Errors

Return structured findings for missing government environmental programme evidence, incompatible quantity or scope, invalid revision, unsupported methodology, and incomplete work. Distinguish an absent input from an explicitly invalid or zero result; surface unresolved references rather than manufacturing defaults. Findings retain the offending record and field identity without unnecessary sensitive values.

# Serialization

Persist a versioned typed representation for government environmental programme: government environmental programme identity and edition, institutional/spatial boundary, period, measured member evidence, unit and completeness; include provenance and disposition. Preserve exact numerical strings/authoritative numeric representations and unit identity without lossy floating-point or arbitrary rounding. Unknown versions and extensions are explicitly unsupported or preserved as opaque, never silently interpreted.

# Testing

Proposed fixture E140-6571 (NotRun): compare same reported total with differing regional scope remains distinct; require distinct or unresolved dispositions as dictated by the invariant: account/programme descriptor not financial authority or legal decision; avoid duplicate cross-region member contribution. For the public sector boundary also verify that equal cross-region outgoing and incoming references represent one transfer. Replay identical inputs in reverse delivery order and require identical canonical outputs with no duplicate effect; verify missing evidence, incompatible scope and cancellation do not report completion. These are acceptance specifications, not executed tests.
