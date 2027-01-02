<!-- Legacy Reader scoped contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the legacy reader contract for Books `container/compatibility`. The pinned owner design declares `src/container/compatibility/legacy_reader.rs` at line 909.

# Does not own

This file does not own organisation authority, identity, role grants, ledger posting, Accounting rules, pricing or replication transport.

# Invariants

Use approved library interfaces for package integrity and confidentiality; never design new primitives. Verify actual package bytes and scope before reference activation; transport metadata is not verified content. For legacy reader, bind the container / compatibility record to a stable scoped reference and effective edition; separate the planned, applied and independently verified states.

# Integration

~~~text
authorized versioned Book package and approved library interfaces
   ↓
Legacy Reader scoped contract
   ↓
verified package reader and selected importer
~~~

# Scalability

No semantic limit is imposed on eligible legacy reader work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ContainerUnsupported`, `ScopeMismatch`, `PackageUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `container_edition`, `book_id`, `manifest_revision`, `scope_ref`, `compatibility_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An archive metadata match with incomplete package bytes is refused without partial import or granting access. File-specific observation to verify: For legacy reader, bind the container / compatibility record to a stable scoped reference and effective edition; separate the planned, applied and independently verified states. Watch the retained prior cut and prove no newly qualified owner outcome from missing evidence.

## As built, 2027-01-02

Built in `legacy_reader.rs`. Tested by `an_old_export_is_read_unverified`.
