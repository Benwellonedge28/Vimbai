# Ownership

This file owns the providers / local module surface contract for Reference Data `providers/local`. The planned target `src/providers/local/mod.rs` appears in the [pinned master](../../../REFERENCE-DATA-DESIGN.md) at source line 749.

Exact repository placement verified against pinned master line 749; planned design only, not implementation evidence.

# Does not own

This file does not own Common numerical or calendar semantics, statutory legal interpretations, accounting standards decisions, market observations, Book permissions or cache storage.

# Invariants

Preserve raw values/units and explicit mapping status. Mapped syntax is not verified authority; collisions and missing required provenance block qualification. Expose the mapped local interfaces: `embedded.rs`, `filesystem_reference.rs`, `imported_package.rs`. Importing the module performs no cache population, authoritative write or reference activation.

Reconciliation rule: Expose exactly embedded.rs, filesystem_reference.rs and imported_package.rs as inert local provider interfaces; importing the facade must not activate a catalogue or conflate source identities.

# Integration

```text
approved source and original versioned package
   ↓
providers / local module surface
   ↓
staged normalized candidates and review
```

Preserve original scoped source and exact evidence; observed, qualified, cached or staged, active, and independently authoritative are distinct.

# Scalability

No semantic limit is imposed on eligible providers / local module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MappingAmbiguous`, `InputMalformed`, `ProvenanceMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_id`, `source_record_id`, `evidence_ref`, `mapping_edition`, `quality_state`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two local descriptors with the same display name and different jurisdiction IDs remain distinct; loading the facade exposes exactly three mapped interfaces and does not create a staged or active reference.

Apply [R02](../../../REFERENCE-DATA-ACCEPTANCE-170.md#r02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
