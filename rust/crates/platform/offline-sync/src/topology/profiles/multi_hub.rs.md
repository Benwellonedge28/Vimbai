<!-- Multi hub; planned design only, no implementation claimed. -->

# Ownership

This file owns the multi hub contract for Offline Sync `topology/profiles`. The pinned owner design declares `src/topology/profiles/multi_hub.rs` at line 773.

# Does not own

This file does not own Book profile selection, identity or grant issuance, security primitives, accounting, ledger posting or durable transaction implementation.

# Invariants

Declared hubs remain separately identified and readiness or progress from one never substitutes for an unobserved sibling. Recheck scope and authorization before effect or disclosure. Device possession, a cached session and backup restore cannot restore revoked authority. Delegate package protection to approved owners. For multi hub, bind the topology / profiles record to a stable scoped reference and effective edition; separate the planned, applied and independently verified states.

# Integration

~~~text
current Tenancy and Access Control decisions and device evidence
   ↓
Multi hub
   ↓
replication admission
~~~

# Scalability

No semantic limit is imposed on eligible multi hub work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `StaleWriter`, `AuthorityRevoked`, `ScopeDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_id`, `device_id`, `authority_revision`, `writer_epoch`, `session_id`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Archived integration scenario: NotRun. An offline device was revoked while disconnected. Its queued draft remains locally pending, and reconnection cannot obtain a protected commit or disclose newly restricted entries. Isolated module check: Two synthetic hubs at revisions R1 and R2 share display label. Projection returns distinct statuses and no qualification from same name.
