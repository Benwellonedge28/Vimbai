# Ownership

This file owns the archive provider contract for Data `ports`. The planned target `src/ports/archive_provider.rs` appears in the [pinned master](../../DATA-DESIGN.md) at pinned source line 675.

# Does not own

This file does not own domain source mutations, Accounting outcomes, access rights, legal determinations or writer activation.

# Invariants

Define dataset scope and stable IDs. Catalogue presence, schema validity and authorized content availability are separate. No dataset lifecycle record can change another owner's source facts. For archive provider, carry ports data with immutable identity, effective scope and version. Evidence from each owner advances only its own outcome.

Archive provider delineates original stable dataset IDs from matching display labels.

# Integration

```text
verified data owner records and versioned catalogue metadata
   ↓
archive provider
   ↓
dataset lifecycle review and qualified reads
```

Preserve original scoped source and exact evidence; observed, staged, reviewed, restored or applied, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible archive provider work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SchemaConflict`, `SourceUnqualified`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `dataset_id`, `schema_edition`, `scope_ref`, `source_revision`, `lineage_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Return two registry datasets with same name in separate scopes. Exact reference keeps separate original records and prevents replacement by label.

Original acceptance context: Apply [D01](../../DATA-ACCEPTANCE-176.md#d01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
