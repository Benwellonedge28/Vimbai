# Ownership

This file owns the pos / inventory module surface contract for Payments `pos/inventory`. The planned target `src/pos/inventory/mod.rs` appears in the [pinned master](../../../PAYMENTS-DESIGN.md) at source line 685.

Exact repository placement verified against [pinned master](../../../PAYMENTS-DESIGN.md) line 685 for `rust/crates/domains/payments/src/pos/inventory/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own payment authorization, instructions, capture, custody, execution, refunds or settlement as external actions; it records independently observed facts only. Accounting and Ledger Services own recognition and posting.

# Invariants

POS ingest, sync accepted, payment evidence, stock acceptance and posting are not the same. Never mint a journal ID, count inventory by assumed movement, or treat unknown terminal state as proof of authority. Replay scoped transaction once. Expose declared child interfaces: `inventory_discrepancy.rs`, `inventory_movement_binding.rs`, `inventory_reconciliation.rs`, `inventory_sync_binding.rs`, `returned_item_binding.rs`, `sold_item_binding.rs`. Import is inert and cannot approve or move money.

Reconciliation rule: inventory reference surface distinguishes POS observation from independently supplied stock owner evidence; direct owner interfaces are exactly sold_item_binding.rs, returned_item_binding.rs, inventory_movement_binding.rs, inventory_sync_binding.rs, inventory_discrepancy.rs, inventory_reconciliation.rs. Merely importing the facade has no effects.

Exact direct planned child contracts: `inventory_discrepancy.rs.md`, `inventory_movement_binding.rs.md`, `inventory_reconciliation.rs.md`, `inventory_sync_binding.rs.md`, `returned_item_binding.rs.md`, `sold_item_binding.rs.md`.

# Integration

```text
qualified scoped till and offline observations
   ↓
pos / inventory module surface
   ↓
owned till evidence and independently verified consumers
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible pos / inventory module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DuplicateConflict`, `SessionUnqualified`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `DeviceId`, `TransactionId`, `OperationId`, `BookScope`, `SessionRef`, `Amount`, `Currency`, `SyncReceipt`, `DomainReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Fixture sale record with no inventory movement receipt remains an unmatched inventory reference; no stock change occurs.

Case trace: [r](../../../PAYMENTS-ACCEPTANCE-158.md#r).

Apply [R](../../../PAYMENTS-ACCEPTANCE-158.md#r) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
