# Ownership

This file owns the quarantine contract for Reference Data `ingestion`. The planned target `src/ingestion/quarantine.rs` appears in the [pinned master](../../REFERENCE-DATA-DESIGN.md) at pinned source line 824.

# Does not own

This file does not own Common numerical or calendar semantics, statutory legal interpretations, accounting standards decisions, market observations, Book permissions or cache storage.

# Invariants

Preserve raw values/units and explicit mapping status. Mapped syntax is not verified authority; collisions and missing required provenance block qualification. For quarantine, link the ingestion record to its original source edition, scope and cutoff. Incomplete evidence may not become a qualified read or published edition.

Retain scoped rejected material and explicit reason independent of legitimate active catalogue exposure; quarantine is not destructive disposal or safe publication.

# Integration

```text
approved source and original versioned package
   ↓
quarantine
   ↓
staged normalized candidates and review
```

Preserve original scoped source and exact evidence; observed, qualified, cached or staged, active, and independently authoritative are distinct.

# Scalability

No semantic limit is imposed on eligible quarantine work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MappingAmbiguous`, `InputMalformed`, `ProvenanceMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_id`, `source_record_id`, `evidence_ref`, `mapping_edition`, `quality_state`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Quarantine one invalid row for candidate R2 and keep it inspectable by authorized review only. Existing live R1 remains unchanged and R2 is not exposed as approved.

Original acceptance context: Apply [R02](../../REFERENCE-DATA-ACCEPTANCE-170.md#r02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
