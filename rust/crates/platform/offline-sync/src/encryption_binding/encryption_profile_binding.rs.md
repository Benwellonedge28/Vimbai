<!-- Encryption Profile Binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the encryption profile binding contract for Offline Sync `encryption_binding`. The pinned owner design declares `src/encryption_binding/encryption_profile_binding.rs` at line 1977.

# Does not own

This file does not own Book profile selection, identity or grant issuance, security primitives, accounting, ledger posting or durable transaction implementation.

# Invariants

Recheck scope and authorization before effect or disclosure. Device possession, a cached session and backup restore cannot restore revoked authority. Delegate package protection to approved owners. For encryption profile binding, consume the approved library/owner interface. Keep package identity and verified-byte status separate from authority, preserve original metadata and reject unsupported editions without weakening protection.

# Integration

~~~text
current Tenancy and Access Control decisions and device evidence
   ↓
Encryption Profile Binding
   ↓
replication admission
~~~

# Scalability

No semantic limit is imposed on eligible encryption profile binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `StaleWriter`, `AuthorityRevoked`, `ScopeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_id`, `device_id`, `authority_revision`, `writer_epoch`, `session_id`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An offline device was revoked while disconnected. Its queued draft remains locally pending, and reconnection cannot obtain a protected commit or disclose newly restricted entries. For the encryption profile binding boundary, assert the named invariant without changing owner state; record missing coverage separately.
