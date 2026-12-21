# Ownership

This file owns the xml contract contract for Reference Data `ingestion/formats`. The planned target `src/ingestion/formats/xml_contract.rs` appears in the [pinned master](../../../REFERENCE-DATA-DESIGN.md) at pinned source line 830.

# Does not own

This file does not own Common numerical or calendar semantics, statutory legal interpretations, accounting standards decisions, market observations, Book permissions or cache storage.

# Invariants

Preserve raw values/units and explicit mapping status. Mapped syntax is not verified authority; collisions and missing required provenance block qualification. For xml contract, link the ingestion / formats record to its original source edition, scope and cutoff. Incomplete evidence may not become a qualified read or published edition.

Accept only the declared approved reference-data document shape and schema edition, preserving duplicate/missing field evidence without fallback.

# Integration

```text
approved source and original versioned package
   ↓
xml contract
   ↓
staged normalized candidates and review
```

Preserve original scoped source and exact evidence; observed, qualified, cached or staged, active, and independently authoritative are distinct.

# Scalability

No semantic limit is imposed on eligible xml contract work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MappingAmbiguous`, `InputMalformed`, `ProvenanceMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_id`, `source_record_id`, `evidence_ref`, `mapping_edition`, `quality_state`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): An isolated synthetic XML with one required ID is valid. Remove it or repeat it under a singular schema and require typed row rejection without constructing a default ID.

Original acceptance context: Apply [R02](../../../REFERENCE-DATA-ACCEPTANCE-170.md#r02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
