# Ownership

This file owns the incremental acquisition contract for Reference Data `acquisition`. The planned target `src/acquisition/incremental_acquisition.rs` appears in the [pinned master](../../REFERENCE-DATA-DESIGN.md) at pinned source line 803.

# Does not own

This file does not own Common numerical or calendar semantics, statutory legal interpretations, accounting standards decisions, market observations, Book permissions or cache storage.

# Invariants

Preserve raw values/units and explicit mapping status. Mapped syntax is not verified authority; collisions and missing required provenance block qualification. For incremental acquisition, link the acquisition record to its original source edition, scope and cutoff. Incomplete evidence may not become a qualified read or published edition.

An incremental update requires the exact expected base revision and change set identity before staging; missing or different base cannot take a partial patch.

# Integration

```text
approved source and original versioned package
   ↓
incremental acquisition
   ↓
staged normalized candidates and review
```

Preserve original scoped source and exact evidence; observed, qualified, cached or staged, active, and independently authoritative are distinct.

# Scalability

No semantic limit is imposed on eligible incremental acquisition work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MappingAmbiguous`, `InputMalformed`, `ProvenanceMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_id`, `source_record_id`, `evidence_ref`, `mapping_edition`, `quality_state`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Apply qualified delta R2→R3 only to R2 in the synthetic fixture. Present the same delta with base R1 and require incompatible revision, no active change.

Original acceptance context: Apply [R02](../../REFERENCE-DATA-ACCEPTANCE-170.md#r02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
