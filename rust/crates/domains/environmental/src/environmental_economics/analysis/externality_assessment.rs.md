# Ownership

This file owns the analysis / externality assessment assessment result within environmental-economic physical and monetary input references. Input contract: input revision references, criterion/method version, result status and limitations. Return a typed externality assessment record/result with its input revision references, applicability and evidence disposition; the meaning of this record is local to the named environmental module.

Master placement: `ENVIRONMENTAL-DESIGN.md`, line 2209, `rust/crates/domains/environmental/src/environmental_economics/analysis/externality_assessment.rs` (planned source).

# Does not own

This file does not own external authority, legal determinations, scientific model implementation, unit arithmetic, identity generation, money representation, financial recognition, journal mutation, settlement or permission decisions. Common supplies typed primitives, authoritative reference systems and reusable mathematical functions; other specialist domains retain their respective results.

# Invariants

- For analysis / externality assessment: assessment states incomplete when necessary criterion input missing.
- Environmental physical quantity and monetary figure retain distinct types; valuation and accounting authority is external.
- The input and output retain Environmental record identity, Book/organisation scope, observation/effective time, source lineage and method revision where applicable. Missing, invalid, provisional and observed zero are not interchangeable.
- Corrected evidence supersedes a specific prior revision without rewriting past observations or issued outputs.

# Integration

```text
resource observations and external domain evidence
    ↓
analysis / externality assessment (assessment result)
    ↓
economic reporting and accounting inputs
```

Pass input revision references, criterion/method version, result status and limitations with explicit completeness and applicability. Emit evidence or a proposed result only, never an implicit external state transition.

# Scalability

No semantic limit is imposed on externality assessment records or their referenced evidence. Stream by scope and stable identity; partition by period or subject only where doing so preserves the assessment result invariants. Execution budgets and continuation are explicit rather than a fixed business limit.

# Determinism

Pin input identities and versions, declared method and applicable reference versions. Canonically order by scope, time, source identity and revision, never arrival order. For analysis / externality assessment, assessment states incomplete when necessary criterion input missing. If the applicable method or evidence changes, emit a new edition rather than replacing the old result.

# Resource safety

Safe Rust only. Use bounded work buffers, incremental evidence traversal and cancellation checkpoints. Return incomplete with an explicit continuation/remaining member set when resource policy prevents completion; never present a partial externality assessment result as complete. Do not request unrelated records or sensitive details when a scoped reference suffices.

# Errors

Return structured findings for missing externality assessment evidence, incompatible quantity or scope, invalid revision, unsupported methodology, and incomplete work. Distinguish an absent input from an explicitly invalid or zero result; surface unresolved references rather than manufacturing defaults. Findings retain the offending record and field identity without unnecessary sensitive values.

# Serialization

Persist a versioned typed representation for analysis / externality assessment: input revision references, criterion/method version, result status and limitations; include provenance and disposition. Preserve exact numerical strings/authoritative numeric representations and unit identity without lossy floating-point or arbitrary rounding. Unknown versions and extensions are explicitly unsupported or preserved as opaque, never silently interpreted.

# Testing

Proposed fixture E138-5961 (NotRun): compare criterion evaluation missing an essential input; require distinct or unresolved dispositions as dictated by the invariant: assessment states incomplete when necessary criterion input missing. For the environmental economics boundary also verify that equal monetary estimate does not establish equal physical quantity. Replay identical inputs in reverse delivery order and require identical canonical outputs with no duplicate effect; verify missing evidence, incompatible scope and cancellation do not report completion. These are acceptance specifications, not executed tests.
