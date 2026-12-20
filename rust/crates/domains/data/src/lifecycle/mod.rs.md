<!-- Src Lifecycle interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `archival.rs`, `disposal.rs`, `expiration.rs`, `legal_hold.rs`, `retention.rs`, `state.rs`, `tombstone.rs`, `verification.rs`. The pinned owner design declares `src/lifecycle/mod.rs` at line 510.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Define dataset scope and stable IDs. Catalogue presence, schema validity and authorized content availability are separate. No dataset lifecycle record can change another owner's source facts. Expose the mapped local interfaces: `archival.rs`, `disposal.rs`, `expiration.rs`, `legal_hold.rs`, `retention.rs`, `state.rs`, `tombstone.rs`, `verification.rs`. Loading a module does not activate permissions or change durable state. Verify the declared composition of these previously qualified child contracts: `archival.rs`, `disposal.rs`, `expiration.rs`, `legal_hold.rs`, `retention.rs`, `state.rs`, `tombstone.rs`, `verification.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
verified data owner records and versioned catalogue metadata
   ↓
Src Lifecycle interface composition
   ↓
dataset lifecycle review and qualified reads
~~~

# Scalability

No semantic limit is imposed on eligible lifecycle module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SchemaConflict`, `SourceUnqualified`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `dataset_id`, `schema_edition`, `scope_ref`, `source_revision`, `lineage_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two scopes use same dataset label; migration preserves independent stable IDs and rejects accidental cross-link. For this module, compare closure over `archival.rs`, `disposal.rs`, `expiration.rs`, `legal_hold.rs`, `retention.rs`, `state.rs`, `tombstone.rs`, `verification.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
