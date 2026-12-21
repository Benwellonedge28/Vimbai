# Ownership

This file owns the environmental compliance profile compliance evidence reference within documentary compliance reference evidence. Input contract: subject record, external source or result ID, effective scope/time, physical observation and supplied status. Return a typed environmental compliance profile record/result with its input revision references, applicability and evidence disposition; the meaning of this record is local to the named environmental module.

Master placement: `ENVIRONMENTAL-DESIGN.md`, line 2308, `rust/crates/domains/environmental/src/compliance/environmental_compliance_profile.rs` (planned source).

# Does not own

This file does not own external authority, legal determinations, scientific model implementation, unit arithmetic, identity generation, money representation, financial recognition, journal mutation, settlement or permission decisions. Common supplies typed primitives, authoritative reference systems and reusable mathematical functions; other specialist domains retain their respective results.

# Invariants

- For environmental compliance profile: read-only evidence does not establish legal compliance, penalty, violation or action; no actual decisions.
- Environmental records reference/version and physical observations only; Compliance and external competent authority determine applicable requirements and compliance.
- The input and output retain Environmental record identity, Book/organisation scope, observation/effective time, source lineage and method revision where applicable. Missing, invalid, provisional and observed zero are not interchangeable.
- Corrected evidence supersedes a specific prior revision without rewriting past observations or issued outputs.

# Integration

```text
external regulation/requirement metadata and observed environmental evidence
    ↓
environmental compliance profile (compliance evidence reference)
    ↓
Compliance owner evidence review
```

Pass subject record, external source or result ID, effective scope/time, physical observation and supplied status with explicit completeness and applicability. Emit evidence or a proposed result only, never an implicit external state transition.

# Scalability

No semantic limit is imposed on environmental compliance profile records or their referenced evidence. Stream by scope and stable identity; partition by period or subject only where doing so preserves the compliance evidence reference invariants. Execution budgets and continuation are explicit rather than a fixed business limit.

# Determinism

Pin input identities and versions, declared method and applicable reference versions. Canonically order by scope, time, source identity and revision, never arrival order. For environmental compliance profile, read-only evidence does not establish legal compliance, penalty, violation or action; no actual decisions. If the applicable method or evidence changes, emit a new edition rather than replacing the old result.

# Resource safety

Safe Rust only. Use bounded work buffers, incremental evidence traversal and cancellation checkpoints. Return incomplete with an explicit continuation/remaining member set when resource policy prevents completion; never present a partial environmental compliance profile result as complete. Do not request unrelated records or sensitive details when a scoped reference suffices.

# Errors

Return structured findings for missing environmental compliance profile evidence, incompatible quantity or scope, invalid revision, unsupported methodology, and incomplete work. Distinguish an absent input from an explicitly invalid or zero result; surface unresolved references rather than manufacturing defaults. Findings retain the offending record and field identity without unnecessary sensitive values.

# Serialization

Persist a versioned typed representation for environmental compliance profile: subject record, external source or result ID, effective scope/time, physical observation and supplied status; include provenance and disposition. Preserve exact numerical strings/authoritative numeric representations and unit identity without lossy floating-point or arbitrary rounding. Unknown versions and extensions are explicitly unsupported or preserved as opaque, never silently interpreted.

# Testing

Proposed fixture E140-5704 (NotRun): compare physical observation present but owner finding unavailable; require distinct or unresolved dispositions as dictated by the invariant: read-only evidence does not establish legal compliance, penalty, violation or action; no actual decisions. For the compliance boundary also verify that same physical value under two requirement versions remains distinct. Replay identical inputs in reverse delivery order and require identical canonical outputs with no duplicate effect; verify missing evidence, incompatible scope and cancellation do not report completion. These are acceptance specifications, not executed tests.
