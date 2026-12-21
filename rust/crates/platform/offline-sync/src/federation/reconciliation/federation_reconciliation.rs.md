<!-- Offline-Sync federation reconciliation; planned design only, no implementation claimed. -->

# Ownership

This file owns the federation reconciliation contract for Offline Sync `federation/reconciliation`. The planned target `src/federation/reconciliation/federation_reconciliation.rs` appears in the pinned master at source line 1843.

# Does not own

This file does not own Book profile selection, identity or grant issuance, security primitives, accounting, ledger posting or durable transaction implementation; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Recheck scope and authorization before effect or disclosure. Device possession, a cached session and backup restore cannot restore revoked authority. Delegate package protection to approved owners. For federation reconciliation, bind the federation / reconciliation record to a stable scoped reference and effective edition; separate the planned, applied and independently verified states.

# Integration

~~~text
current Tenancy and Access Control decisions and device evidence
   ↓
Offline-Sync federation reconciliation
   ↓
replication admission
~~~

# Scalability

No semantic limit is imposed on eligible federation reconciliation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `StaleWriter`, `AuthorityRevoked`, `ScopeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_id`, `device_id`, `authority_revision`, `writer_epoch`, `session_id`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** An offline device was revoked while disconnected. Its queued draft remains locally pending, and reconnection cannot obtain a protected commit or disclose newly restricted entries. Separately verify this federation reconciliation read model reports unavailable rather than making an unqualified owner result appear complete.
