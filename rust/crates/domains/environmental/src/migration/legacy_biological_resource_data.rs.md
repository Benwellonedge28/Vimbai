# Ownership

This file owns the legacy biological resource data migration review evidence within environmental migration evidence. Input contract: legacy source record identity and version, destination/mapping reference, supplied legacy biological resource data disposition and completeness. Return a typed legacy biological resource data record/result with its input revision references, applicability and evidence disposition; the meaning of this record is local to the named environmental module.

Master placement: `ENVIRONMENTAL-DESIGN.md`, line 3326, `rust/crates/domains/environmental/src/migration/legacy_biological_resource_data.rs` (planned source).

# Does not own

This file does not own external authority, legal determinations, scientific model implementation, unit arithmetic, identity generation, money representation, financial recognition, journal mutation, settlement or permission decisions. Common supplies typed primitives, authoritative reference systems and reusable mathematical functions; other specialist domains retain their respective results.

# Invariants

- For legacy biological resource data: no migration action; retain original identities, physical exactness and exceptions; missing mapping cannot imply cutover.
- Stable IDs and source lineage preserved; no cutover or write procedure.
- The input and output retain Environmental record identity, Book/organisation scope, observation/effective time, source lineage and method revision where applicable. Missing, invalid, provisional and observed zero are not interchangeable.
- Corrected evidence supersedes a specific prior revision without rewriting past observations or issued outputs.

# Integration

```text
legacy record and destination descriptors
    ↓
legacy biological resource data (migration review evidence)
    ↓
migration review and reconciliation
```

Pass legacy source record identity and version, destination/mapping reference, supplied legacy biological resource data disposition and completeness with explicit completeness and applicability. Emit evidence or a proposed result only, never an implicit external state transition.

# Scalability

No semantic limit is imposed on legacy biological resource data records or their referenced evidence. Stream by scope and stable identity; partition by period or subject only where doing so preserves the migration review evidence invariants. Execution budgets and continuation are explicit rather than a fixed business limit.

# Determinism

Pin input identities and versions, declared method and applicable reference versions. Canonically order by scope, time, source identity and revision, never arrival order. For legacy biological resource data, no migration action; retain original identities, physical exactness and exceptions; missing mapping cannot imply cutover. If the applicable method or evidence changes, emit a new edition rather than replacing the old result.

# Resource safety

Safe Rust only. Use bounded work buffers, incremental evidence traversal and cancellation checkpoints. Return incomplete with an explicit continuation/remaining member set when resource policy prevents completion; never present a partial legacy biological resource data result as complete. Do not request unrelated records or sensitive details when a scoped reference suffices.

# Errors

Return structured findings for missing legacy biological resource data evidence, incompatible quantity or scope, invalid revision, unsupported methodology, and incomplete work. Distinguish an absent input from an explicitly invalid or zero result; surface unresolved references rather than manufacturing defaults. Findings retain the offending record and field identity without unnecessary sensitive values.

# Serialization

Persist a versioned typed representation for legacy biological resource data: legacy source record identity and version, destination/mapping reference, supplied legacy biological resource data disposition and completeness; include provenance and disposition. Preserve exact numerical strings/authoritative numeric representations and unit identity without lossy floating-point or arbitrary rounding. Unknown versions and extensions are explicitly unsupported or preserved as opaque, never silently interpreted.

# Testing

Proposed fixture E140-6341 (NotRun): compare source and destination display labels same but independently verified mapping absent; require distinct or unresolved dispositions as dictated by the invariant: no migration action; retain original identities, physical exactness and exceptions; missing mapping cannot imply cutover. For the migration boundary also verify that same display label not verified correspondence. Replay identical inputs in reverse delivery order and require identical canonical outputs with no duplicate effect; verify missing evidence, incompatible scope and cancellation do not report completion. These are acceptance specifications, not executed tests.
