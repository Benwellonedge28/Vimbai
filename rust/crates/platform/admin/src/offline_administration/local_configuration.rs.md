<!-- Admin local configuration; planned design only, no implementation claimed. -->

# Ownership

This file owns the local configuration contract for Admin `offline_administration`. The planned target `src/offline_administration/local_configuration.rs` appears in the pinned master at source line 2273.

# Does not own

This file does not own identity, Book grants, security or ledger policy, deployment execution, data plane records, regulated transactions or arbitrary remote execution; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Bulk jobs preserve per-item status with exact original IDs; approvals are scoped to immutable reviewed revisions. Offline queues and restore copies cannot reuse stale authority. For local configuration, pin exact intended scope, payload and effective edition. Separate draft, scope check, approval, applied state and ownership evidence.

# Integration

~~~text
approved change manifest and durable per-object outcomes
   ↓
Admin local configuration
   ↓
safe recovery and verification
~~~

# Scalability

No semantic limit is imposed on eligible local configuration work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CommitUnknown`, `StaleAuthority`, `MigrationMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_ref`, `item_id`, `operation_id`, `checkpoint`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** After a crash, one durable configuration change is recovered, one pending remains pending; no whole-batch blanket success or duplicate change. Separately verify this local configuration read model reports unavailable rather than making an unqualified owner result appear complete.
