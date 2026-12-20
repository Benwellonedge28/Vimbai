<!-- Src Performance interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `damaged_stock_ratio.rs`, `days_inventory_binding.rs`, `expiry_exposure.rs`, `gross_margin_binding.rs`, `inventory_age.rs`, `inventory_turnover_binding.rs`, `metric_definition.rs`, `operational_snapshot.rs`, `order_fill_rate.rs`, `picking_accuracy.rs`, `receiving_accuracy.rs`, `reservation_fulfilment.rs`, `shrinkage_rate.rs`, `stock_accuracy.rs`, `stock_availability.rs`, `stockout_frequency.rs`, `storage_duration.rs`, `warehouse_utilisation.rs`. The pinned owner design declares `src/performance/mod.rs` at line 2362.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Integrate scoped revision and durable inventory receipt. Unknown outcomes resolve by original operation and unchanged payload. Offline or restored snapshots remain provisional until current writer authority, evidence and expected revisions qualify. Use bounded native concurrency and explicit backlog status. Expose these mapped children: `damaged_stock_ratio.rs`, `days_inventory_binding.rs`, `expiry_exposure.rs`, `gross_margin_binding.rs`, `inventory_age.rs`, `inventory_turnover_binding.rs`, `metric_definition.rs`, `operational_snapshot.rs`, `order_fill_rate.rs`, `picking_accuracy.rs`, `receiving_accuracy.rs`, `reservation_fulfilment.rs`, `shrinkage_rate.rs`, `stock_accuracy.rs`, `stock_availability.rs`, `stockout_frequency.rs`, `storage_duration.rs`, `warehouse_utilisation.rs`. Module load is inert and cannot alter stock, offer or approval. Verify the declared composition of these previously qualified child contracts: `damaged_stock_ratio.rs`, `days_inventory_binding.rs`, `expiry_exposure.rs`, `gross_margin_binding.rs`, `inventory_age.rs`, `inventory_turnover_binding.rs`, `metric_definition.rs`, `operational_snapshot.rs`, `order_fill_rate.rs`, `picking_accuracy.rs`, `receiving_accuracy.rs`, `reservation_fulfilment.rs`, `shrinkage_rate.rs`, `stock_accuracy.rs`, `stock_availability.rs`, `stockout_frequency.rs`, `storage_duration.rs`, `warehouse_utilisation.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
original scoped stock operation and durable source evidence
   ↓
Src Performance interface composition
   ↓
recoverable stock state and checkpoint
~~~

# Scalability

No semantic limit is imposed on eligible performance module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `StaleFence`, `RevisionConflict`, `ScopeRevoked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OriginalOperationId`, `Scope`, `ExpectedRevision`, `Fence`, `OwnerCommitReceipt`, `MovementSequence`, `Watermark`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Inventory movement commits, reply is lost, and the client retries. Lookup yields one immutable movement and one exact quantity effect; changed payload conflicts instead of applying again. For this module, compare closure over `damaged_stock_ratio.rs`, `days_inventory_binding.rs`, `expiry_exposure.rs`, `gross_margin_binding.rs`, `inventory_age.rs`, `inventory_turnover_binding.rs`, `metric_definition.rs`, `operational_snapshot.rs`, `order_fill_rate.rs`, `picking_accuracy.rs`, `receiving_accuracy.rs`, `reservation_fulfilment.rs`, `shrinkage_rate.rs`, `stock_accuracy.rs`, `stock_availability.rs`, `stockout_frequency.rs`, `storage_duration.rs`, `warehouse_utilisation.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
