# Ownership

This file owns the lifecycle / termination externally supplied termination status evidence within external right-descriptor evidence. Input contract: original request or record identity, prior/current revision, external termination result reference, effective date, scope and completeness. Return a typed termination record/result with its input revision references, applicability and evidence disposition; the meaning of this record is local to the named environmental module.

Master placement: `ENVIRONMENTAL-DESIGN.md`, line 1690, `rust/crates/domains/environmental/src/environmental_rights/lifecycle/termination.rs` (planned source).

# Does not own

This file does not own external authority, legal determinations, scientific model implementation, unit arithmetic, identity generation, money representation, financial recognition, journal mutation, settlement or permission decisions. Common supplies typed primitives, authoritative reference systems and reusable mathematical functions; other specialist domains retain their respective results.

# Invariants

- For lifecycle / termination: termination request or local label does not establish external completed effect; no execution, authorization, lifecycle mechanism or legal determination is specified.
- Descriptor scope, subject, quantity, validity and externally supplied status are separate; no permit decisions, interpretation, authority grant or utilisation action.
- The input and output retain Environmental record identity, Book/organisation scope, observation/effective time, source lineage and method revision where applicable. Missing, invalid, provisional and observed zero are not interchangeable.
- Corrected evidence supersedes a specific prior revision without rewriting past observations or issued outputs.

# Integration

```text
externally supplied right records and environmental scope observations
    ↓
lifecycle / termination (externally supplied termination status evidence)
    ↓
environmental boundary and rights-evidence review
```

Pass original request or record identity, prior/current revision, external termination result reference, effective date, scope and completeness with explicit completeness and applicability. Emit evidence or a proposed result only, never an implicit external state transition.

# Scalability

No semantic limit is imposed on termination records or their referenced evidence. Stream by scope and stable identity; partition by period or subject only where doing so preserves the externally supplied termination status evidence invariants. Execution budgets and continuation are explicit rather than a fixed business limit.

# Determinism

Pin input identities and versions, declared method and applicable reference versions. Canonically order by scope, time, source identity and revision, never arrival order. For lifecycle / termination, termination request or local label does not establish external completed effect; no execution, authorization, lifecycle mechanism or legal determination is specified. If the applicable method or evidence changes, emit a new edition rather than replacing the old result.

# Resource safety

Safe Rust only. Use bounded work buffers, incremental evidence traversal and cancellation checkpoints. Return incomplete with an explicit continuation/remaining member set when resource policy prevents completion; never present a partial termination result as complete. Do not request unrelated records or sensitive details when a scoped reference suffices.

# Errors

Return structured findings for missing termination evidence, incompatible quantity or scope, invalid revision, unsupported methodology, and incomplete work. Distinguish an absent input from an explicitly invalid or zero result; surface unresolved references rather than manufacturing defaults. Findings retain the offending record and field identity without unnecessary sensitive values.

# Serialization

Persist a versioned typed representation for lifecycle / termination: original request or record identity, prior/current revision, external termination result reference, effective date, scope and completeness; include provenance and disposition. Preserve exact numerical strings/authoritative numeric representations and unit identity without lossy floating-point or arbitrary rounding. Unknown versions and extensions are explicitly unsupported or preserved as opaque, never silently interpreted.

# Testing

Proposed fixture E140-6032 (NotRun): compare termination request supplied without independently confirmed owner result; require distinct or unresolved dispositions as dictated by the invariant: termination request or local label does not establish external completed effect; no execution, authorization, lifecycle mechanism or legal determination is specified. For the environmental rights boundary also verify that right descriptor present without supplied applicable status remains unresolved. Replay identical inputs in reverse delivery order and require identical canonical outputs with no duplicate effect; verify missing evidence, incompatible scope and cancellation do not report completion. These are acceptance specifications, not executed tests.
