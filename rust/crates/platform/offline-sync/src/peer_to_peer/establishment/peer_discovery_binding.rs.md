<!-- Offline-Sync peer discovery binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the peer discovery binding contract for Offline Sync `peer_to_peer/establishment`. The planned target `src/peer_to_peer/establishment/peer_discovery_binding.rs` appears in the pinned master at source line 1793.

# Does not own

This file does not own Book profile selection, identity or grant issuance, security primitives, accounting, ledger posting or durable transaction implementation; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Recheck scope and authorization before effect or disclosure. Device possession, a cached session and backup restore cannot restore revoked authority. Delegate package protection to approved owners. For peer discovery binding, enforce current scope and emit versioned, redacted output. Visibility and delivery outcome must not be interpreted as an authority decision.

# Integration

~~~text
current Tenancy and Access Control decisions and device evidence
   ↓
Offline-Sync peer discovery binding
   ↓
replication admission
~~~

# Scalability

No semantic limit is imposed on eligible peer discovery binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `StaleWriter`, `AuthorityRevoked`, `ScopeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_id`, `device_id`, `authority_revision`, `writer_epoch`, `session_id`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** An offline device was revoked while disconnected. Its queued draft remains locally pending, and reconnection cannot obtain a protected commit or disclose newly restricted entries. Separately verify this peer discovery binding read model reports unavailable rather than making an unqualified owner result appear complete.
