# Ownership

This file owns the imports / emission factor import emission factor import evidence within environmental data exchange metadata. Input contract: external emission factor source identity/version, original scoped record IDs, schema/unit mapping and supplied import outcome. Return a typed emission factor import record/result with its input revision references, applicability and evidence disposition; the meaning of this record is local to the named environmental module.

Master placement: `ENVIRONMENTAL-DESIGN.md`, line 3289, `rust/crates/domains/environmental/src/interoperability/imports/emission_factor_import.rs` (planned source).

# Does not own

This file does not own external authority, legal determinations, scientific model implementation, unit arithmetic, identity generation, money representation, financial recognition, journal mutation, settlement or permission decisions. Common supplies typed primitives, authoritative reference systems and reusable mathematical functions; other specialist domains retain their respective results.

# Invariants

- For imports / emission factor import: import staging is not persisted acceptance or independent verification; unsupported fields explicit, no external connection/operation.
- Schema, mapping, units, revision and source identities pinned; unmapped records stay unresolved.
- The input and output retain Environmental record identity, Book/organisation scope, observation/effective time, source lineage and method revision where applicable. Missing, invalid, provisional and observed zero are not interchangeable.
- Corrected evidence supersedes a specific prior revision without rewriting past observations or issued outputs.

# Integration

```text
source schema and external owner evidence
    ↓
imports / emission factor import (emission factor import evidence)
    ↓
typed exchange result review
```

Pass external emission factor source identity/version, original scoped record IDs, schema/unit mapping and supplied import outcome with explicit completeness and applicability. Emit evidence or a proposed result only, never an implicit external state transition.

# Scalability

No semantic limit is imposed on emission factor import records or their referenced evidence. Stream by scope and stable identity; partition by period or subject only where doing so preserves the emission factor import evidence invariants. Execution budgets and continuation are explicit rather than a fixed business limit.

# Determinism

Pin input identities and versions, declared method and applicable reference versions. Canonically order by scope, time, source identity and revision, never arrival order. For imports / emission factor import, import staging is not persisted acceptance or independent verification; unsupported fields explicit, no external connection/operation. If the applicable method or evidence changes, emit a new edition rather than replacing the old result.

# Resource safety

Safe Rust only. Use bounded work buffers, incremental evidence traversal and cancellation checkpoints. Return incomplete with an explicit continuation/remaining member set when resource policy prevents completion; never present a partial emission factor import result as complete. Do not request unrelated records or sensitive details when a scoped reference suffices.

# Errors

Return structured findings for missing emission factor import evidence, incompatible quantity or scope, invalid revision, unsupported methodology, and incomplete work. Distinguish an absent input from an explicitly invalid or zero result; surface unresolved references rather than manufacturing defaults. Findings retain the offending record and field identity without unnecessary sensitive values.

# Serialization

Persist a versioned typed representation for imports / emission factor import: external emission factor source identity/version, original scoped record IDs, schema/unit mapping and supplied import outcome; include provenance and disposition. Preserve exact numerical strings/authoritative numeric representations and unit identity without lossy floating-point or arbitrary rounding. Unknown versions and extensions are explicitly unsupported or preserved as opaque, never silently interpreted.

# Testing

Proposed fixture E140-6196 (NotRun): compare emission factor input appears twice under same original source identity; do not infer two accepted records; require distinct or unresolved dispositions as dictated by the invariant: import staging is not persisted acceptance or independent verification; unsupported fields explicit, no external connection/operation. For the interoperability boundary also verify that same label across versions not canonical correspondence. Replay identical inputs in reverse delivery order and require identical canonical outputs with no duplicate effect; verify missing evidence, incompatible scope and cancellation do not report completion. These are acceptance specifications, not executed tests.
