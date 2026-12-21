# Ownership

This file owns the ingestion contract for Data `benches`. The planned target `benches/ingestion.rs` appears in the [pinned master](../DATA-DESIGN.md) at source line 726.

Exact planned placement: [pinned master](../DATA-DESIGN.md) at source line 726; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own domain source mutations, Accounting outcomes, access rights, legal determinations or writer activation.

# Invariants

No unrestricted sharing, arbitrary actions or new cryptographic primitives. Apply current scoped policy to export, redacting hidden metadata and diagnostic references. Use synthetic ingestion fixtures, verify exact expected outcome and no unintended writes. No physical equipment operations, live money effects or external test targets.

Reconciliation rule: Benchmark staged office stationery data ingestion with independent per-row identities and rejection states, not an implicit business effect.

# Integration

```text
scoped datasets and permitted evidence summaries
   ↓
ingestion
   ↓
authorized export and verification
```

Preserve original scoped source and exact evidence; observed, staged, reviewed, restored or applied, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible ingestion work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DisclosureDenied`, `ProjectionIncomplete`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_ref`, `projection_revision`, `audience_ref`, `retention_class`, `status_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Feed 1001 records, of which 1000 have distinct identifiers and one has missing ID; report 1000 staged and one rejected row without creating a sales record.

Apply [D04](../DATA-ACCEPTANCE-176.md#d04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
