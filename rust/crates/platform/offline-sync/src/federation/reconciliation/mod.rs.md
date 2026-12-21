<!-- Src Federation Reconciliation module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named reconciliation module interfaces, including `federation_reconciliation.rs`, `namespace_reconciliation.rs`. The pinned owner design declares `src/federation/reconciliation/mod.rs` at line 1839.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Recheck scope and authorization before effect or disclosure. Device possession, a cached session and backup restore cannot restore revoked authority. Delegate package protection to approved owners. Expose only these mapped local interfaces: `duplicate_replica_resolution.rs`, `federation_divergence.rs`, `federation_reconciliation.rs`, `namespace_reconciliation.rs`. Importing the module changes no authority or durable state. Expose each previously verified child interface only in its declared role: `federation_reconciliation.rs`, `namespace_reconciliation.rs`. Importing the group dispatches no work.

# Integration

~~~text
current Tenancy and Access Control decisions and device evidence
   ↓
Src Federation Reconciliation module boundary
   ↓
replication admission
~~~

# Scalability

No semantic limit is imposed on eligible federation / reconciliation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `StaleWriter`, `AuthorityRevoked`, `ScopeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_id`, `device_id`, `authority_revision`, `writer_epoch`, `session_id`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An offline device was revoked while disconnected. Its queued draft remains locally pending, and reconnection cannot obtain a protected commit or disclose newly restricted entries. In a synthetic composition fixture, import each previously qualified child (`federation_reconciliation.rs`, `namespace_reconciliation.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
