<!-- Books validation; planned design only, no implementation claimed. -->

# Ownership

This file owns the validation contract for Books `container/serialization`. The planned target `src/container/serialization/validation.rs` appears in the pinned master at source line 839.

# Does not own

This file does not own organisation authority, identity, role grants, ledger posting, Accounting rules, pricing or replication transport; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Use approved library interfaces for package integrity and confidentiality; never design new primitives. Verify actual package bytes and scope before reference activation; transport metadata is not verified content. For validation, bind the container / serialization record to a stable scoped reference and effective edition; separate the planned, applied and independently verified states.

# Integration

~~~text
authorized versioned Book package and approved library interfaces
   ↓
Books validation
   ↓
verified package reader and selected importer
~~~

# Scalability

No semantic limit is imposed on eligible validation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ContainerUnsupported`, `ScopeMismatch`, `PackageUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `container_edition`, `book_id`, `manifest_revision`, `scope_ref`, `compatibility_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** An archive metadata match with incomplete package bytes is refused without partial import or granting access. Separately verify this validation read model reports unavailable rather than making an unqualified owner result appear complete.

## As built, 2027-01-02

Built in `validation.rs`. Tested by `a_zero_is_present_and_a_missing_field_is_not`.
