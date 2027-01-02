<!-- Components / schema versions; planned design only, no implementation claimed. -->

# Ownership

This file owns the schema versions contract for Books `components`. The planned target `src/components/schema_versions.rs` appears in the [pinned master](../../BOOKS-DESIGN.md) at source line 722.

# Does not own

This file does not own organisation authority, identity, role grants, ledger posting, Accounting rules, pricing or replication transport. No protected action is initiated here.

# Invariants

Use approved library interfaces for package integrity and confidentiality; never design new primitives. Verify actual package bytes and scope before reference activation; transport metadata is not verified content. For schema versions, bind the components record to a stable scoped reference and effective edition; separate the planned, applied and independently verified states. Return internal administrative evidence only. Archived authority never activates a writer, sync, or posting.

# Integration

~~~text
authorized versioned Book package and approved library interfaces
   ↓
Components / schema versions
   ↓
verified package reader and selected importer
~~~

# Scalability

No semantic limit is imposed on eligible schema versions work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ContainerUnsupported`, `ScopeMismatch`, `PackageUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `container_edition`, `book_id`, `manifest_revision`, `scope_ref`, `compatibility_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Use positive and violating scoped fixtures for this rule: For schema versions, bind the components record to a stable scoped reference and effective edition; separate the planned, applied and independently verified states. Keep the count and labels equal but swap one owning identity or version; the candidate fails cutover and the original remains readable.

## As built, 2027-01-02

Built in `schema_versions.rs`. Tested by `an_unread_version_is_named`.
