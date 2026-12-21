# Ownership

This file owns the environmental right validation validation result within environmental diagnostic evidence. Input contract: record identity, evaluated revision, applicable rule and findings. Return a typed environmental right validation record/result with its input revision references, applicability and evidence disposition; the meaning of this record is local to the named environmental module.

Master placement: `ENVIRONMENTAL-DESIGN.md`, line 3383, `rust/crates/domains/environmental/src/validation/environmental_right_validation.rs` (planned source).

# Does not own

This file does not own external authority, legal determinations, scientific model implementation, unit arithmetic, identity generation, money representation, financial recognition, journal mutation, settlement or permission decisions. Common supplies typed primitives, authoritative reference systems and reusable mathematical functions; other specialist domains retain their respective results.

# Invariants

- For environmental right validation: validation is read-only; incomplete distinct from invalid.
- Validation is read-only and returns complete, incomplete, inconsistent or unsupported evidence rather than making missing values valid.
- The input and output retain Environmental record identity, Book/organisation scope, observation/effective time, source lineage and method revision where applicable. Missing, invalid, provisional and observed zero are not interchangeable.
- Corrected evidence supersedes a specific prior revision without rewriting past observations or issued outputs.

# Integration

```text
typed proposed record and relevant evidence
    ↓
environmental right validation (validation result)
    ↓
reviewed validation result
```

Pass record identity, evaluated revision, applicable rule and findings with explicit completeness and applicability. Emit evidence or a proposed result only, never an implicit external state transition.

# Scalability

No semantic limit is imposed on environmental right validation records or their referenced evidence. Stream by scope and stable identity; partition by period or subject only where doing so preserves the validation result invariants. Execution budgets and continuation are explicit rather than a fixed business limit.

# Determinism

Pin input identities and versions, declared method and applicable reference versions. Canonically order by scope, time, source identity and revision, never arrival order. For environmental right validation, validation is read-only; incomplete distinct from invalid. If the applicable method or evidence changes, emit a new edition rather than replacing the old result.

# Resource safety

Safe Rust only. Use bounded work buffers, incremental evidence traversal and cancellation checkpoints. Return incomplete with an explicit continuation/remaining member set when resource policy prevents completion; never present a partial environmental right validation result as complete. Do not request unrelated records or sensitive details when a scoped reference suffices.

# Errors

Return structured findings for missing environmental right validation evidence, incompatible quantity or scope, invalid revision, unsupported methodology, and incomplete work. Distinguish an absent input from an explicitly invalid or zero result; surface unresolved references rather than manufacturing defaults. Findings retain the offending record and field identity without unnecessary sensitive values.

# Serialization

Persist a versioned typed representation for environmental right validation: record identity, evaluated revision, applicable rule and findings; include provenance and disposition. Preserve exact numerical strings/authoritative numeric representations and unit identity without lossy floating-point or arbitrary rounding. Unknown versions and extensions are explicitly unsupported or preserved as opaque, never silently interpreted.

# Testing

Proposed fixture E138-6883 (NotRun): compare absent input versus malformed input; require distinct or unresolved dispositions as dictated by the invariant: validation is read-only; incomplete distinct from invalid. For the validation boundary also verify that equal quantity with incompatible dimensions remains invalid. Replay identical inputs in reverse delivery order and require identical canonical outputs with no duplicate effect; verify missing evidence, incompatible scope and cancellation do not report completion. These are acceptance specifications, not executed tests.
