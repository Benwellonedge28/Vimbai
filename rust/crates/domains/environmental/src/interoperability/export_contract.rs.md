# Ownership

This file owns the export contract documentary export envelope within environmental data exchange metadata. Input contract: schema version, selected record identities/revisions, source scope, unit/precision and completeness. Return a typed export contract record/result with its input revision references, applicability and evidence disposition; the meaning of this record is local to the named environmental module.

Master placement: `ENVIRONMENTAL-DESIGN.md`, line 3275, `rust/crates/domains/environmental/src/interoperability/export_contract.rs` (planned source).

# Does not own

This file does not own external authority, legal determinations, scientific model implementation, unit arithmetic, identity generation, money representation, financial recognition, journal mutation, settlement or permission decisions. Common supplies typed primitives, authoritative reference systems and reusable mathematical functions; other specialist domains retain their respective results.

# Invariants

- For export contract: serialization evidence not actual external publication or transfer.
- Schema, mapping, units, revision and source identities pinned; unmapped records stay unresolved.
- The input and output retain Environmental record identity, Book/organisation scope, observation/effective time, source lineage and method revision where applicable. Missing, invalid, provisional and observed zero are not interchangeable.
- Corrected evidence supersedes a specific prior revision without rewriting past observations or issued outputs.

# Integration

```text
source schema and external owner evidence
    ↓
export contract (documentary export envelope)
    ↓
typed exchange result review
```

Pass schema version, selected record identities/revisions, source scope, unit/precision and completeness with explicit completeness and applicability. Emit evidence or a proposed result only, never an implicit external state transition.

# Scalability

No semantic limit is imposed on export contract records or their referenced evidence. Stream by scope and stable identity; partition by period or subject only where doing so preserves the documentary export envelope invariants. Execution budgets and continuation are explicit rather than a fixed business limit.

# Determinism

Pin input identities and versions, declared method and applicable reference versions. Canonically order by scope, time, source identity and revision, never arrival order. For export contract, serialization evidence not actual external publication or transfer. If the applicable method or evidence changes, emit a new edition rather than replacing the old result.

# Resource safety

Safe Rust only. Use bounded work buffers, incremental evidence traversal and cancellation checkpoints. Return incomplete with an explicit continuation/remaining member set when resource policy prevents completion; never present a partial export contract result as complete. Do not request unrelated records or sensitive details when a scoped reference suffices.

# Errors

Return structured findings for missing export contract evidence, incompatible quantity or scope, invalid revision, unsupported methodology, and incomplete work. Distinguish an absent input from an explicitly invalid or zero result; surface unresolved references rather than manufacturing defaults. Findings retain the offending record and field identity without unnecessary sensitive values.

# Serialization

Persist a versioned typed representation for export contract: schema version, selected record identities/revisions, source scope, unit/precision and completeness; include provenance and disposition. Preserve exact numerical strings/authoritative numeric representations and unit identity without lossy floating-point or arbitrary rounding. Unknown versions and extensions are explicitly unsupported or preserved as opaque, never silently interpreted.

# Testing

Proposed fixture E140-6183 (NotRun): compare partial export cannot be represented as complete; require distinct or unresolved dispositions as dictated by the invariant: serialization evidence not actual external publication or transfer. For the interoperability boundary also verify that same label across versions not canonical correspondence. Replay identical inputs in reverse delivery order and require identical canonical outputs with no duplicate effect; verify missing evidence, incompatible scope and cancellation do not report completion. These are acceptance specifications, not executed tests.
