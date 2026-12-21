# Ownership

This file owns the ingestion / formats module surface contract for Reference Data `ingestion/formats`. The planned target `src/ingestion/formats/mod.rs` appears in the [pinned master](../../../REFERENCE-DATA-DESIGN.md) at source line 827.


Exact planned placement: [pinned master](../../../REFERENCE-DATA-DESIGN.md) at source line 827; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own Common numerical or calendar semantics, statutory legal interpretations, accounting standards decisions, market observations, Book permissions or cache storage.

# Invariants

Preserve raw values/units and explicit mapping status. Mapped syntax is not verified authority; collisions and missing required provenance block qualification. Expose the mapped local interfaces: `archive_contract.rs`, `csv_contract.rs`, `extensible_format.rs`, `json_contract.rs`, `spreadsheet_contract.rs`, `xml_contract.rs`. Importing the module performs no cache population, authoritative write or reference activation.

Reconciliation rule: The formats facade does not infer canonical meaning from a parsed representation; source format and raw representation provenance remain explicit.

# Integration

```text
approved source and original versioned package
   ↓
ingestion / formats module surface
   ↓
staged normalized candidates and review
```

Preserve original scoped source and exact evidence; observed, qualified, cached or staged, active, and independently authoritative are distinct.

# Scalability

No semantic limit is imposed on eligible ingestion / formats module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MappingAmbiguous`, `InputMalformed`, `ProvenanceMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_id`, `source_record_id`, `evidence_ref`, `mapping_edition`, `quality_state`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific acceptance (NotRun): CSV value 001 and JSON text value 001 share display text but retain distinct raw format metadata, with no automatic conversion into an integer.

Apply [R02](../../../REFERENCE-DATA-ACCEPTANCE-170.md#r02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
