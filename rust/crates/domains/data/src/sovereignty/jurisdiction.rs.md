# Ownership

This file owns the jurisdiction contract for Data `sovereignty`. The planned target `src/sovereignty/jurisdiction.rs` appears in the [pinned master](../../DATA-DESIGN.md) at source line 503.

Exact planned placement: [pinned master](../../DATA-DESIGN.md) at source line 503; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own domain source mutations, Accounting outcomes, access rights, legal determinations or writer activation.

# Invariants

No unrestricted sharing, arbitrary actions or new cryptographic primitives. Apply current scoped policy to export, redacting hidden metadata and diagnostic references. For jurisdiction, carry sovereignty data with immutable identity, effective scope and version. Evidence from each owner advances only its own outcome.

Reconciliation rule: Preserve the externally supplied jurisdiction-reference document and version independent of displayed geographic labels; no legal interpretation.

# Integration

```text
scoped datasets and permitted evidence summaries
   ↓
jurisdiction
   ↓
authorized export and verification
```

Preserve original scoped source and exact evidence; observed, staged, reviewed, restored or applied, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible jurisdiction work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DisclosureDenied`, `ProjectionIncomplete`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_ref`, `projection_revision`, `audience_ref`, `retention_class`, `status_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A toy dataset has source reference J1 edition 2; rename its location label and read J1 edition 2 unchanged.

Apply [D04](../../DATA-ACCEPTANCE-176.md#d04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
