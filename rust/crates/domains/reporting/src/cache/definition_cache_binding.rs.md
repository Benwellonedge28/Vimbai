<!-- Reporting definition cache binding contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the definition cache binding contract for Reporting `cache`. The planned target `src/cache/definition_cache_binding.rs` appears in the pinned master at source line 2738.

# Does not own

This file does not own source mutations, Accounting recognition, Ledger posting, settlement, provider delivery, access grants, document engine or pure mathematics; no publication, authority change, financial effect or mutation of owner records.

# Invariants

Treat events as input, not audit or execution receipt. Deduplicate by owner+event ID and qualify gap-free watermark. Use cooperative cancellation and resolve lost receipts by original operation; restore does not reactivate writer or recipient permission. Carry definition cache binding with the exact qualified cache record. Do not infer another scope, source revision or owner outcome

# Integration

~~~text
approved source events and immutable snapshots
   ↓
Reporting definition cache binding contract
   ↓
consistent reporting projection, resume and replay
~~~

# Scalability

No semantic limit is imposed on eligible definition cache binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect

# Errors

Return `OutcomeUnknown`, `SourceGap`, `StaleSnapshot`, `AuthorityRevoked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved

# Serialization

Version `OperationId`, `Scope`, `SnapshotId`, `OwnerSequence`, `Fence`, `Watermark`, `Cursor`, `CommitOrDeliveryReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ

# Testing

**Proposed; NotRun.** Scenario anchor—not runtime evidence: Duplicate event 7 updates once. Event 9 before 8 is incomplete, not a committed watermark of 9. An already issued report does not change after repair. Check the definition cache binding boundary against the named owner proof.
