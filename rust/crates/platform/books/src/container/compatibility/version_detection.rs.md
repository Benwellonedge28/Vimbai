<!-- Container / version detection; planned design only, no implementation claimed. -->

# Ownership

This file owns the version detection contract for Books `container/compatibility`. The planned target `src/container/compatibility/version_detection.rs` appears in the [pinned master](../../../BOOKS-DESIGN.md) at source line 908.

# Does not own

This file does not own organisation authority, identity, role grants, ledger posting, Accounting rules, pricing or replication transport. No protected effect is executed here.

# Invariants

Use approved library interfaces for package integrity and confidentiality; never design new primitives. Verify actual package bytes and scope before reference activation; transport metadata is not verified content. For version detection, bind the container / compatibility record to a stable scoped reference and effective edition; separate the planned, applied and independently verified states. Only original scoped Book evidence qualifies history; it cannot enable sync, activate a writer, or change access.

# Integration

~~~text
authorized versioned Book package and approved library interfaces
   ↓
Container / version detection
   ↓
verified package reader and selected importer
~~~

# Scalability

No semantic limit is imposed on eligible version detection work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ContainerUnsupported`, `ScopeMismatch`, `PackageUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `container_edition`, `book_id`, `manifest_revision`, `scope_ref`, `compatibility_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/container/compatibility/version_detection.rs, use an isolated fixture for this contract: For version detection, bind the container / compatibility record to a stable scoped reference and effective edition; separate the planned, applied and independently verified states. Keep count and display label equal, swap the single owner ID or edition governed here, and require an explicit incompatibility without coalescing old records.

## As built, 2027-01-02

Built in `version_detection.rs`. Tested by `the_version_is_read_from_the_header`.
