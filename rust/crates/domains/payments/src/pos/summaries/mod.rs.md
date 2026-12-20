<!-- Src Pos Summaries interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `cashier_summary.rs`, `operational_metrics.rs`, `refund_summary.rs`, `sales_summary.rs`, `session_summary.rs`, `tender_summary.rs`, `terminal_summary.rs`. The pinned owner design declares `src/pos/summaries/mod.rs` at line 704.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

POS ingest, sync accepted, payment evidence, stock acceptance and posting are not the same. Never mint a journal ID, count inventory by assumed movement, or treat unknown terminal state as proof of authority. Replay scoped transaction once. Expose declared child interfaces: `cashier_summary.rs`, `operational_metrics.rs`, `refund_summary.rs`, `sales_summary.rs`, `session_summary.rs`, `tender_summary.rs`, `terminal_summary.rs`. Import is inert and cannot approve or move money. Verify the declared composition of these previously qualified child contracts: `cashier_summary.rs`, `operational_metrics.rs`, `refund_summary.rs`, `sales_summary.rs`, `session_summary.rs`, `tender_summary.rs`, `terminal_summary.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified scoped till and offline observations
   ↓
Src Pos Summaries interface composition
   ↓
owned till evidence and independently verified consumers
~~~

# Scalability

No semantic limit is imposed on eligible pos / summaries module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DuplicateConflict`, `SessionUnqualified`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `DeviceId`, `TransactionId`, `OperationId`, `BookScope`, `SessionRef`, `Amount`, `Currency`, `SyncReceipt`, `DomainReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A terminal submits the same original transaction twice after power loss. Preserve one observation. Sync may succeed while inventory and external settlement remain unverified. For this module, compare closure over `cashier_summary.rs`, `operational_metrics.rs`, `refund_summary.rs`, `sales_summary.rs`, `session_summary.rs`, `tender_summary.rs`, `terminal_summary.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
