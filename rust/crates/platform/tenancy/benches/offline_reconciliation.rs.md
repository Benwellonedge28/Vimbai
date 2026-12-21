<!-- Offline Reconciliation; planned design only, no implementation claimed. -->

# Ownership

This file owns the offline reconciliation contract for Tenancy `benches`. The pinned owner design declares `benches/offline_reconciliation.rs` at line 1998.

# Does not own

This file does not own authentication, Book containers, ledger posting, general policy evaluation, commercial entitlement or replication protocol.

# Invariants

Events expose exact committed lifecycle facts only to eligible consumers; transport receipt and diagnostic visibility confer no access grants. Run offline reconciliation with isolated synthetic data; capture owned outcomes and cross-scope negative assertions. A benchmark cannot qualify semantic acceptance.

# Integration

~~~text
committed tenant changes and sanitized fixture metadata
   ↓
Offline Reconciliation
   ↓
scoped observability and verification
~~~

# Scalability

No semantic limit is imposed on eligible offline reconciliation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EvidenceMissing`, `ScopeDenied`, `DeliveryUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `tenant_id`, `event_id`, `source_revision`, `access_ref`, `receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. One queued membership event precedes revocation; recipient checks are repeated at delivery, and the message cannot authorize protected activity. For the offline reconciliation boundary, assert the named invariant without changing owner state; record missing coverage separately.
