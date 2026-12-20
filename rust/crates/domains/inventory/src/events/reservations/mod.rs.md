<!-- Events reservations interface boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the scoped events reservations public surface, including reservation_expired.rs, reservation_fulfilled.rs, reservation_released.rs, stock_reserved.rs. The pinned owner design declares `src/events/reservations/mod.rs` at line 3086.

# Does not own

This file does not own Catalogue offering definitions, Costing methods, Accounting recognition, Ledger posting, settlement or controlled physical operations.

# Invariants

Integrate scoped revision and durable inventory receipt. Unknown outcomes resolve by original operation and unchanged payload. Offline or restored snapshots remain provisional until current writer authority, evidence and expected revisions qualify. Use bounded native concurrency and explicit backlog status. Expose these mapped children: `reservation_expired.rs`, `reservation_fulfilled.rs`, `reservation_released.rs`, `stock_reserved.rs`. Module load is inert and cannot alter stock, offer or approval.

# Integration

~~~text
original scoped stock operation and durable source evidence
   ↓
Events reservations interface boundary
   ↓
recoverable stock state and checkpoint
~~~

# Scalability

No semantic limit is imposed on eligible events / reservations module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `StaleFence`, `RevisionConflict`, `ScopeRevoked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OriginalOperationId`, `Scope`, `ExpectedRevision`, `Fence`, `OwnerCommitReceipt`, `MovementSequence`, `Watermark`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Inventory movement commits, reply is lost, and the client retries. Lookup yields one immutable movement and one exact quantity effect; changed payload conflicts instead of applying again. For events reservations, use the following isolated fixture assertion: Import the named documented public surface for reservation_expired.rs, reservation_fulfilled.rs, reservation_released.rs, stock_reserved.rs in a synthetic fixture. Observe no owner effects from import. The actual case call returns a typed result under its original scope without substituting missing owner evidence.
