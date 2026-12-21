<!-- Admin entitlement freshness binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the entitlement freshness binding contract for Admin `offline_administration`. The planned target `src/offline_administration/entitlement_freshness_binding.rs` appears in the pinned master at source line 2280.

# Does not own

This file does not own identity, Book grants, security or ledger policy, deployment execution, data plane records, regulated transactions or arbitrary remote execution; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Bulk jobs preserve per-item status with exact original IDs; approvals are scoped to immutable reviewed revisions. Offline queues and restore copies cannot reuse stale authority. For entitlement freshness binding, use current scoped owner evidence. Input-provided labels are not verified claims, and health, commercial access and technical visibility cannot create grants.

# Integration

~~~text
approved change manifest and durable per-object outcomes
   ↓
Admin entitlement freshness binding
   ↓
safe recovery and verification
~~~

# Scalability

No semantic limit is imposed on eligible entitlement freshness binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CommitUnknown`, `StaleAuthority`, `MigrationMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_ref`, `item_id`, `operation_id`, `checkpoint`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** After a crash, one durable configuration change is recovered, one pending remains pending; no whole-batch blanket success or duplicate change. Separately verify this entitlement freshness binding read model reports unavailable rather than making an unqualified owner result appear complete.
