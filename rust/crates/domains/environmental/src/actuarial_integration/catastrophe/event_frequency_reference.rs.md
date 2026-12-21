# Ownership

This file owns the catastrophe / event frequency reference actuarial external evidence reference within environmental evidence handoff to Common Actuarial. Input contract: event/exposure identity, assumptions and model reference, scope, period, uncertainty and evidence state. Return a typed event frequency reference record/result with its input revision references, applicability and evidence disposition; the meaning of this record is local to the named environmental module.

Master placement: `ENVIRONMENTAL-DESIGN.md`, line 2485, `rust/crates/domains/environmental/src/actuarial_integration/catastrophe/event_frequency_reference.rs` (planned source).

# Does not own

This file does not own external authority, legal determinations, scientific model implementation, unit arithmetic, identity generation, money representation, financial recognition, journal mutation, settlement or permission decisions. Common supplies typed primitives, authoritative reference systems and reusable mathematical functions; other specialist domains retain their respective results.

# Invariants

- For catastrophe / event frequency reference: Environmental records inputs/references, not loss modelling or forecast algorithm.
- Environmental projects explicit physical evidence and stable references only; Common Actuarial owns its interpretation, calculation and authoritative result; no journal posting, settlement, permission, valuation or recognition is inferred.
- The input and output retain Environmental record identity, Book/organisation scope, observation/effective time, source lineage and method revision where applicable. Missing, invalid, provisional and observed zero are not interchangeable.
- Corrected evidence supersedes a specific prior revision without rewriting past observations or issued outputs.

# Integration

```text
qualified Environmental evidence and independently supplied owner references
    ↓
catastrophe / event frequency reference (actuarial external evidence reference)
    ↓
Common Actuarial request or reconciliation review
```

Pass event/exposure identity, assumptions and model reference, scope, period, uncertainty and evidence state with explicit completeness and applicability. Emit evidence or a proposed result only, never an implicit external state transition.

# Scalability

No semantic limit is imposed on event frequency reference records or their referenced evidence. Stream by scope and stable identity; partition by period or subject only where doing so preserves the actuarial external evidence reference invariants. Execution budgets and continuation are explicit rather than a fixed business limit.

# Determinism

Pin input identities and versions, declared method and applicable reference versions. Canonically order by scope, time, source identity and revision, never arrival order. For catastrophe / event frequency reference, Environmental records inputs/references, not loss modelling or forecast algorithm. If the applicable method or evidence changes, emit a new edition rather than replacing the old result.

# Resource safety

Safe Rust only. Use bounded work buffers, incremental evidence traversal and cancellation checkpoints. Return incomplete with an explicit continuation/remaining member set when resource policy prevents completion; never present a partial event frequency reference result as complete. Do not request unrelated records or sensitive details when a scoped reference suffices.

# Errors

Return structured findings for missing event frequency reference evidence, incompatible quantity or scope, invalid revision, unsupported methodology, and incomplete work. Distinguish an absent input from an explicitly invalid or zero result; surface unresolved references rather than manufacturing defaults. Findings retain the offending record and field identity without unnecessary sensitive values.

# Serialization

Persist a versioned typed representation for catastrophe / event frequency reference: event/exposure identity, assumptions and model reference, scope, period, uncertainty and evidence state; include provenance and disposition. Preserve exact numerical strings/authoritative numeric representations and unit identity without lossy floating-point or arbitrary rounding. Unknown versions and extensions are explicitly unsupported or preserved as opaque, never silently interpreted.

# Testing

Proposed fixture E138-5466 (NotRun): compare external model result absent for observed exposure; require distinct or unresolved dispositions as dictated by the invariant: Environmental records inputs/references, not loss modelling or forecast algorithm. For the actuarial integration boundary also verify that same environmental quantity with a missing external result must remain a pending handoff. Replay identical inputs in reverse delivery order and require identical canonical outputs with no duplicate effect; verify missing evidence, incompatible scope and cancellation do not report completion. These are acceptance specifications, not executed tests.
