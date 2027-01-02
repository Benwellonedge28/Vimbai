<!-- Books recovery slot; planned design only, no implementation claimed. -->

# Ownership

This file owns the recovery slot contract for Books `container/key_envelopes`. The planned target `src/container/key_envelopes/recovery_slot.rs` appears in the pinned master at source line 827.

# Does not own

This file does not own organisation authority, identity, role grants, ledger posting, Accounting rules, pricing or replication transport; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Use approved library interfaces for package integrity and confidentiality; never design new primitives. Verify actual package bytes and scope before reference activation; transport metadata is not verified content. For recovery slot, preserve original IDs, cutoff and metadata; verify scoped crosswalks and retain read-only staging until independently authorized. Never restore revoked authority or silently relabel data.

# Integration

~~~text
authorized versioned Book package and approved library interfaces
   ↓
Books recovery slot
   ↓
verified package reader and selected importer
~~~

# Scalability

No semantic limit is imposed on eligible recovery slot work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ContainerUnsupported`, `ScopeMismatch`, `PackageUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `container_edition`, `book_id`, `manifest_revision`, `scope_ref`, `compatibility_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** An archive metadata match with incomplete package bytes is refused without partial import or granting access. Separately verify this recovery slot read model reports unavailable rather than making an unqualified owner result appear complete.

## As built, 2027-01-02

Built in `recovery_slot.rs`. Tested by `recovery_brings_back_data_not_roles`.
