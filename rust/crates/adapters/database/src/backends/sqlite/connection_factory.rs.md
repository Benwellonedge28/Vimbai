<!-- Connection factory; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/backends/sqlite/connection_factory.rs` responsibility in the [Database design](../../../DATABASE-DESIGN.md). Create explicit approved provider connections with required flags and lifetimes; do not recreate an empty database after a failed open without explicit creation. No Rust source exists at this planned path in the verified revision. The pinned owner design declares `src/backends/sqlite/connection_factory.rs` at line 513.

# Does not own

This file does not own application access policy, cryptographic primitives, authority issuance, source-domain accounting meaning or the business decision to post or move money.

# Invariants

A constructed provider handle remains pending until its matching scope passes local startup observation. Create explicit approved provider connections with required flags and lifetimes; do not recreate an empty database after a failed open without explicit creation. Qualify the applicable `StoreGeneration, BookScope, SchemaRevision, OperationRef` at current scope, role and provider epoch. Return typed observed state and evidence; no alternate provider or weaker behavior is selected after a refusal.

# Integration

~~~text
Approved local SQLite path and schema profile
   ↓
Connection factory
   ↓
Qualified local persistence or read result
~~~

# Scalability

No semantic limit is imposed on the number of records, Books or historical operations. Constrain execution using configured per-work budgets and stable, cut-bound continuation. An incomplete stream or partial set is not a qualified result.

# Determinism

Use fixed operation identity, authorized scope, expected revision and pinned cut for logical results. Provider scheduling and physical row order never decide posting eligibility, stable projection ordering or migration equivalence.

# Resource safety

Use safe Rust and established provider libraries. Track reservation and cancellation separately from operation outcome; do not leak pooled sessions, raw secrets or unrestricted queries. Stage before irreversible publication and verify isolated evidence.

# Errors

Distinguish `WrongGeneration, RevisionConflict or UnverifiedCapability` and invalid input. Known precommit rejection is not identical to unknown post-submit outcome; retain original key and reconcile through verified provider lookup.

# Serialization

Version the relevant `StoreGeneration, BookScope, SchemaRevision, OperationRef`; encode exact IDs, units and Money without rounding, and preserve absent, explicit null and zero. Public provider results expose safe evidence references instead of credentials, connection strings or raw records.

# Testing

**Proposed; NotRun.** Archived integration scenario: Sqlite General  /  NotRun. After a compatible schema change, compare exact decimal text, null/missing/zero and scoped lookup results before and after opening the same on-disk generation, including a foreign-scope lookup. Isolated module check: Two isolated SQLite paths share a display name; only the requested path's successful open qualifies its connection descriptor.
