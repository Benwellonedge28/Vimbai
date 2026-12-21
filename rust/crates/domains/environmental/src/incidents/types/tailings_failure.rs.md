# Ownership

This file owns the types / tailings failure tailings failure incident classification record within environmental incident evidence. Input contract: event identity, type code/release, affected medium/resource, scoped observation references, time and evidence status. Return a typed tailings failure record/result with its input revision references, applicability and evidence disposition; the meaning of this record is local to the named environmental module.

Master placement: `ENVIRONMENTAL-DESIGN.md`, line 1896, `rust/crates/domains/environmental/src/incidents/types/tailings_failure.rs` (planned source).

# Does not own

This file does not own external authority, legal determinations, scientific model implementation, unit arithmetic, identity generation, money representation, financial recognition, journal mutation, settlement or permission decisions. Common supplies typed primitives, authoritative reference systems and reusable mathematical functions; other specialist domains retain their respective results.

# Invariants

- For types / tailings failure: category metadata does not prescribe response, handling, exposure procedures or legal consequence; no unobserved harm inference.
- Event identity, report time, affected medium, observed damage and correction history are distinct; no operational response, harm inference or notification.
- The input and output retain Environmental record identity, Book/organisation scope, observation/effective time, source lineage and method revision where applicable. Missing, invalid, provisional and observed zero are not interchangeable.
- Corrected evidence supersedes a specific prior revision without rewriting past observations or issued outputs.

# Integration

```text
incident reports and scoped observations
    ↓
types / tailings failure (tailings failure incident classification record)
    ↓
incident review and remediation evidence
```

Pass event identity, type code/release, affected medium/resource, scoped observation references, time and evidence status with explicit completeness and applicability. Emit evidence or a proposed result only, never an implicit external state transition.

# Scalability

No semantic limit is imposed on tailings failure records or their referenced evidence. Stream by scope and stable identity; partition by period or subject only where doing so preserves the tailings failure incident classification record invariants. Execution budgets and continuation are explicit rather than a fixed business limit.

# Determinism

Pin input identities and versions, declared method and applicable reference versions. Canonically order by scope, time, source identity and revision, never arrival order. For types / tailings failure, category metadata does not prescribe response, handling, exposure procedures or legal consequence; no unobserved harm inference. If the applicable method or evidence changes, emit a new edition rather than replacing the old result.

# Resource safety

Safe Rust only. Use bounded work buffers, incremental evidence traversal and cancellation checkpoints. Return incomplete with an explicit continuation/remaining member set when resource policy prevents completion; never present a partial tailings failure result as complete. Do not request unrelated records or sensitive details when a scoped reference suffices.

# Errors

Return structured findings for missing tailings failure evidence, incompatible quantity or scope, invalid revision, unsupported methodology, and incomplete work. Distinguish an absent input from an explicitly invalid or zero result; surface unresolved references rather than manufacturing defaults. Findings retain the offending record and field identity without unnecessary sensitive values.

# Serialization

Persist a versioned typed representation for types / tailings failure: event identity, type code/release, affected medium/resource, scoped observation references, time and evidence status; include provenance and disposition. Preserve exact numerical strings/authoritative numeric representations and unit identity without lossy floating-point or arbitrary rounding. Unknown versions and extensions are explicitly unsupported or preserved as opaque, never silently interpreted.

# Testing

Proposed fixture E140-6156 (NotRun): compare category reported but measured effect unavailable; require distinct or unresolved dispositions as dictated by the invariant: category metadata does not prescribe response, handling, exposure procedures or legal consequence; no unobserved harm inference. For the incidents boundary also verify that two reports referencing same incident remain one identity. Replay identical inputs in reverse delivery order and require identical canonical outputs with no duplicate effect; verify missing evidence, incompatible scope and cancellation do not report completion. These are acceptance specifications, not executed tests.
