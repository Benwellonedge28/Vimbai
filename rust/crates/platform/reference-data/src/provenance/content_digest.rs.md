# Ownership

This file owns the content digest contract for Reference Data `provenance`. The planned target `src/provenance/content_digest.rs` appears in the [pinned master](../../REFERENCE-DATA-DESIGN.md) at source line 988.

Exact repository placement verified against pinned master line 988; planned design only, not implementation evidence.

# Does not own

This file does not own Common numerical or calendar semantics, statutory legal interpretations, accounting standards decisions, market observations, Book permissions or cache storage.

# Invariants

Preserve raw values/units and explicit mapping status. Mapped syntax is not verified authority; collisions and missing required provenance block qualification. For content digest, link the provenance record to its original source edition, scope and cutoff. Incomplete evidence may not become a qualified read or published edition.

Reconciliation rule: An inert digest reference records its named algorithm edition and the specific original source edition; matching labels do not establish authoritative provenance.

# Integration

```text
approved source and original versioned package
   ↓
content digest
   ↓
staged normalized candidates and review
```

Preserve original scoped source and exact evidence; observed, qualified, cached or staged, active, and independently authoritative are distinct.

# Scalability

No semantic limit is imposed on eligible content digest work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MappingAmbiguous`, `InputMalformed`, `ProvenanceMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_id`, `source_record_id`, `evidence_ref`, `mapping_edition`, `quality_state`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two synthetic package descriptors share a display name but have different digest references; distinguish the package editions and leave provenance unqualified.

Apply [R02](../../REFERENCE-DATA-ACCEPTANCE-170.md#r02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
