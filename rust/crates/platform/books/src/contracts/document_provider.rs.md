<!-- Contracts / document provider; planned design only, no implementation claimed. -->

# Ownership

This file owns the document provider contract for Books `contracts`. The planned target `src/contracts/document_provider.rs` appears in the [pinned master](../../BOOKS-DESIGN.md) at source line 405.

# Does not own

This file does not own organisation authority, identity, role grants, ledger posting, Accounting rules, pricing or replication transport. No crypto implementation, protected execution or repository change.

# Invariants

Use approved library interfaces for package integrity and confidentiality; never design new primitives. Verify actual package bytes and scope before reference activation; transport metadata is not verified content. For document provider, bind the contracts record to a stable scoped reference and effective edition; separate the planned, applied and independently verified states. Reconcile original stable Book, owner and source edition; equal counts or labels do not repair a broken relationship.

# Integration

~~~text
authorized versioned Book package and approved library interfaces
   ↓
Contracts / document provider
   ↓
Authorized internal Book status or evidence consumer; source context: verified package reader and selected importer
~~~

# Scalability

No semantic limit is imposed on eligible document provider work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ContainerUnsupported`, `ScopeMismatch`, `PackageUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `container_edition`, `book_id`, `manifest_revision`, `scope_ref`, `compatibility_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** On isolated Book fixtures verify use approved library interfaces for package integrity and confidentiality; never design new primitives. Verify actual package bytes and scope before reference activation; transport metadata is not verified content. For document provider, bind the contracts record to a stable scoped reference and effective edition; separate the planned, applied and independently verified states. A violating edition or mismatched scoped identity cannot change an existing authoritative owner record. Reconcile original stable Book, owner and source edition; equal counts or labels do not repair a broken relationship.

## As built, 2027-01-02

Built in `document_provider.rs`. Tested by `only_an_applied_verified_document_of_this_edition_is_usable`.
