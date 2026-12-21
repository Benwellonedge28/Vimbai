<!-- Batch; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/backends/sqlite/records/batch.rs` responsibility in the Database design. Respect declared atomic batch boundary, prevalidate scope and conditions, and never fake atomicity via committed chunks. The pinned owner design declares `src/backends/sqlite/records/batch.rs` at line 544.

# Does not own

This file does not own application access policy, cryptographic primitives, authority issuance, source-domain accounting meaning or the business decision to post or move money.

# Invariants

Respect declared atomic batch boundary, prevalidate scope and conditions, and never fake atomicity via committed chunks. Qualify the applicable `StoreGeneration, BookScope, SchemaRevision, OperationRef` at current scope, role and provider epoch. Return typed observed state and evidence; no alternate provider or weaker behavior is selected after a refusal.

# Integration

~~~text
Approved local SQLite path and schema profile
   ↓
Batch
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

**Proposed; NotRun.** Fixture expected outcome: After a compatible schema change, compare exact decimal text, null/missing/zero and scoped lookup results before and after opening the same on-disk generation, including a foreign-scope lookup. Module assertion: The compatible reopened generation must supply distinct absent/null/zero roundtrips across the complete batch. When one scoped member fails admission, do not call partial visibility an atomic batch completion.
