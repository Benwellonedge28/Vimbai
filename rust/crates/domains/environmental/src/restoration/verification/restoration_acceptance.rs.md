# Ownership

This file owns the verification / restoration acceptance external acceptance evidence reference within environmental restoration physical progress. Input contract: restoration record revision, supplied independent acceptance result, scope and observation links. Return a typed restoration acceptance record/result with its input revision references, applicability and evidence disposition; the meaning of this record is local to the named environmental module.

Master placement: `ENVIRONMENTAL-DESIGN.md`, line 1788, `rust/crates/domains/environmental/src/restoration/verification/restoration_acceptance.rs` (planned source).

# Does not own

This file does not own external authority, legal determinations, scientific model implementation, unit arithmetic, identity generation, money representation, financial recognition, journal mutation, settlement or permission decisions. Common supplies typed primitives, authoritative reference systems and reusable mathematical functions; other specialist domains retain their respective results.

# Invariants

- For verification / restoration acceptance: acknowledged activity not authoritative obligation release; no actual acceptance decision.
- Work completion, target achievement and independently supported ecological outcome are separate; baseline revision cannot erase earlier result.
- The input and output retain Environmental record identity, Book/organisation scope, observation/effective time, source lineage and method revision where applicable. Missing, invalid, provisional and observed zero are not interchangeable.
- Corrected evidence supersedes a specific prior revision without rewriting past observations or issued outputs.

# Integration

```text
baseline, work records and ecological monitoring
    ↓
verification / restoration acceptance (external acceptance evidence reference)
    ↓
restoration assessment and obligation evidence
```

Pass restoration record revision, supplied independent acceptance result, scope and observation links with explicit completeness and applicability. Emit evidence or a proposed result only, never an implicit external state transition.

# Scalability

No semantic limit is imposed on restoration acceptance records or their referenced evidence. Stream by scope and stable identity; partition by period or subject only where doing so preserves the external acceptance evidence reference invariants. Execution budgets and continuation are explicit rather than a fixed business limit.

# Determinism

Pin input identities and versions, declared method and applicable reference versions. Canonically order by scope, time, source identity and revision, never arrival order. For verification / restoration acceptance, acknowledged activity not authoritative obligation release; no actual acceptance decision. If the applicable method or evidence changes, emit a new edition rather than replacing the old result.

# Resource safety

Safe Rust only. Use bounded work buffers, incremental evidence traversal and cancellation checkpoints. Return incomplete with an explicit continuation/remaining member set when resource policy prevents completion; never present a partial restoration acceptance result as complete. Do not request unrelated records or sensitive details when a scoped reference suffices.

# Errors

Return structured findings for missing restoration acceptance evidence, incompatible quantity or scope, invalid revision, unsupported methodology, and incomplete work. Distinguish an absent input from an explicitly invalid or zero result; surface unresolved references rather than manufacturing defaults. Findings retain the offending record and field identity without unnecessary sensitive values.

# Serialization

Persist a versioned typed representation for verification / restoration acceptance: restoration record revision, supplied independent acceptance result, scope and observation links; include provenance and disposition. Preserve exact numerical strings/authoritative numeric representations and unit identity without lossy floating-point or arbitrary rounding. Unknown versions and extensions are explicitly unsupported or preserved as opaque, never silently interpreted.

# Testing

Proposed fixture E139-6707 (NotRun): compare work complete without supplied acceptance result; require distinct or unresolved dispositions as dictated by the invariant: acknowledged activity not authoritative obligation release; no actual acceptance decision. For the restoration boundary also verify that completed activity with unresolved residual damage is not confirmed restoration. Replay identical inputs in reverse delivery order and require identical canonical outputs with no duplicate effect; verify missing evidence, incompatible scope and cancellation do not report completion. These are acceptance specifications, not executed tests.
