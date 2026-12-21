# Ownership

This file owns the pos / batches module surface contract for Payments `pos/batches`. The planned target `src/pos/batches/mod.rs` appears in the [pinned master](../../../PAYMENTS-DESIGN.md) at source line 666.

Exact repository placement verified against [pinned master](../../../PAYMENTS-DESIGN.md) line 666 for `rust/crates/domains/payments/src/pos/batches/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own payment authorization, instructions, capture, custody, execution, refunds or settlement as external actions; it records independently observed facts only. Accounting and Ledger Services own recognition and posting.

# Invariants

POS ingest, sync accepted, payment evidence, stock acceptance and posting are not the same. Never mint a journal ID, count inventory by assumed movement, or treat unknown terminal state as proof of authority. Replay scoped transaction once. Expose declared child interfaces: `batch_identity.rs`, `batch_intake.rs`, `batch_reconciliation.rs`, `batch_replay.rs`, `batch_result.rs`, `batch_validation.rs`, `partial_batch.rs`. Import is inert and cannot approve or move money.

Reconciliation rule: POS batch reader preserves batch identity and declared record coverage distinct from provider or ledger effects; direct owner interfaces are exactly batch_intake.rs, batch_identity.rs, batch_validation.rs, batch_result.rs, partial_batch.rs, batch_replay.rs, batch_reconciliation.rs. Merely importing the facade has no effects.

Exact direct planned child contracts: `batch_identity.rs.md`, `batch_intake.rs.md`, `batch_reconciliation.rs.md`, `batch_replay.rs.md`, `batch_result.rs.md`, `batch_validation.rs.md`, `partial_batch.rs.md`.

# Integration

```text
qualified scoped till and offline observations
   ↓
pos / batches module surface
   ↓
owned till evidence and independently verified consumers
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible pos / batches module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DuplicateConflict`, `SessionUnqualified`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `DeviceId`, `TransactionId`, `OperationId`, `BookScope`, `SessionRef`, `Amount`, `Currency`, `SyncReceipt`, `DomainReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Batches B1 complete and B2 incomplete contain the same first page count; expose separate coverage statuses, no sync or posting operation.

Case trace: [r](../../../PAYMENTS-ACCEPTANCE-158.md#r).

Apply [R](../../../PAYMENTS-ACCEPTANCE-158.md#r) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
