<!-- Src Distributed Composition interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `aggregate_result_binding.rs`, `distributed_completeness.rs`, `duplicate_population_guard.rs`, `partition_merge.rs`, `partition_report.rs`. The pinned owner design declares `src/distributed/composition/mod.rs` at line 2631.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Treat events as input, not audit or execution receipt. Deduplicate by owner+event ID and qualify gap-free watermark. Use cooperative cancellation and resolve lost receipts by original operation; restore does not reactivate writer or recipient permission. Expose only declared child interfaces: `aggregate_result_binding.rs`, `distributed_completeness.rs`, `duplicate_population_guard.rs`, `partition_merge.rs`, `partition_report.rs`. Import does not render, publish, transmit or grant access. Verify the declared composition of these previously qualified child contracts: `aggregate_result_binding.rs`, `distributed_completeness.rs`, `duplicate_population_guard.rs`, `partition_merge.rs`, `partition_report.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved source events and immutable snapshots
   ↓
Src Distributed Composition interface composition
   ↓
consistent reporting projection, resume and replay
~~~

# Scalability

No semantic limit is imposed on eligible distributed / composition module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `SourceGap`, `StaleSnapshot`, `AuthorityRevoked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `SnapshotId`, `OwnerSequence`, `Fence`, `Watermark`, `Cursor`, `CommitOrDeliveryReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Duplicate event 7 updates once. Event 9 before 8 is incomplete, not a committed watermark of 9. An already issued report does not change after repair. For this module, compare closure over `aggregate_result_binding.rs`, `distributed_completeness.rs`, `duplicate_population_guard.rs`, `partition_merge.rs`, `partition_report.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
