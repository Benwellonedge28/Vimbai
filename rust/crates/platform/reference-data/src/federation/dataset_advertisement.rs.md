# Ownership

This file owns the dataset advertisement contract for Reference Data `federation`. The planned target `src/federation/dataset_advertisement.rs` appears in the [pinned master](../../REFERENCE-DATA-DESIGN.md) at pinned source line 1649.

# Does not own

This file does not own Common numerical or calendar semantics, statutory legal interpretations, accounting standards decisions, market observations, Book permissions or cache storage.

# Invariants

Verify actual bytes with established integrity interfaces, completeness, scope and edition before activation. Partial transfer or stale offline metadata cannot prove current reference data. For dataset advertisement, link the federation record to its original source edition, scope and cutoff. Incomplete evidence may not become a qualified read or published edition.

An advertisement exposes only approved catalogue metadata for the named release; availability does not promise acquisition or local activation.

# Integration

```text
approved package metadata and qualified destination scope
   ↓
dataset advertisement
   ↓
staged replica activation
```

Preserve original scoped source and exact evidence; observed, qualified, cached or staged, active, and independently authoritative are distinct.

# Scalability

No semantic limit is imposed on eligible dataset advertisement work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PackageIncomplete`, `ScopeMismatch`, `VersionStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `package_id`, `content_ref`, `scope_ref`, `checkpoint`, `edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Tenant-approved peers can see synthetic release R3 identity but no content was transferred. Retain R2 active locally and no receipt for R3.

Original acceptance context: Apply [R05](../../REFERENCE-DATA-ACCEPTANCE-170.md#r05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
