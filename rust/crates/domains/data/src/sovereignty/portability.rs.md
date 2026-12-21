# Ownership

This file owns the portability contract for Data `sovereignty`. The planned target `src/sovereignty/portability.rs` appears in the [pinned master](../../DATA-DESIGN.md) at source line 507.

Exact planned placement: [pinned master](../../DATA-DESIGN.md) at source line 507; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own domain source mutations, Accounting outcomes, access rights, legal determinations or writer activation.

# Invariants

No unrestricted sharing, arbitrary actions or new cryptographic primitives. Apply current scoped policy to export, redacting hidden metadata and diagnostic references. For portability, carry sovereignty data with immutable identity, effective scope and version. Evidence from each owner advances only its own outcome.

Reconciliation rule: A dataset portability metadata record retains supplied export descriptor and source cut separately from any actual completed migration or disclosure.

# Integration

```text
scoped datasets and permitted evidence summaries
   ↓
portability
   ↓
authorized export and verification
```

Preserve original scoped source and exact evidence; observed, staged, reviewed, restored or applied, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible portability work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DisclosureDenied`, `ProjectionIncomplete`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_ref`, `projection_revision`, `audience_ref`, `retention_class`, `status_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Mock export metadata E1 references snapshot S2 and no verified import result; display E1 and S2 and import unknown.

Apply [D04](../../DATA-ACCEPTANCE-176.md#d04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
