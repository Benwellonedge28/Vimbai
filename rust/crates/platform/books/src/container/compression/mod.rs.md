# Ownership

This file owns the container / compression module surface contract for Books `container/compression`. The planned target `src/container/compression/mod.rs` appears in the [pinned master](../../../BOOKS-DESIGN.md) at source line 868.

Exact planned placement: [pinned master](../../../BOOKS-DESIGN.md) at source line 868; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own organisation authority, identity, role grants, ledger posting, Accounting rules, pricing or replication transport.

# Invariants

Use approved library interfaces for package integrity and confidentiality; never design new primitives. Verify actual package bytes and scope before reference activation; transport metadata is not verified content. Expose only these mapped local interfaces: `decoder.rs`, `encoder.rs`, `profiles.rs`, `resource_guards.rs`. Importing the module changes no authority or durable state.

Reconciliation rule: Compression facade presents declared encoding edition and observed preprocessing result metadata separately from verified package completeness or content permission, without codec implementation. Direct child contracts: `decoder.rs`, `encoder.rs`, `profiles.rs`, `resource_guards.rs`.

# Integration

```text
authorized versioned Book package and approved library interfaces
   ↓
container / compression module surface
   ↓
verified package reader and selected importer
```

Preserve original scoped source and exact evidence; locally saved, transport accepted, durably stored, applied by owner, and posted are distinct.

# Scalability

No semantic limit is imposed on eligible container / compression module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ContainerUnsupported`, `ScopeMismatch`, `PackageUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `container_edition`, `book_id`, `manifest_revision`, `scope_ref`, `compatibility_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Mock P compression descriptor edition2 and encode observation present but full verification missing. Display encoding observation and package qualification unknown.

Apply [B03](../../../BOOKS-ACCEPTANCE-167.md#b03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

## As built, 2027-01-02

Built in `mod.rs`.
