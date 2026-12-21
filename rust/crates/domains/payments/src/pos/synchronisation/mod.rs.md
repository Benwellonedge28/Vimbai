# Ownership

This file owns the pos / synchronisation module surface contract for Payments `pos/synchronisation`. The planned target `src/pos/synchronisation/mod.rs` appears in the [pinned master](../../../PAYMENTS-DESIGN.md) at source line 694.

Exact repository placement verified against [pinned master](../../../PAYMENTS-DESIGN.md) line 694 for `rust/crates/domains/payments/src/pos/synchronisation/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own payment authorization, instructions, capture, custody, execution, refunds or settlement as external actions; it records independently observed facts only. Accounting and Ledger Services own recognition and posting.

# Invariants

POS ingest, sync accepted, payment evidence, stock acceptance and posting are not the same. Never mint a journal ID, count inventory by assumed movement, or treat unknown terminal state as proof of authority. Replay scoped transaction once. Expose declared child interfaces: `missing_transaction.rs`, `offline_taking.rs`, `out_of_order_transaction.rs`, `replay_detection.rs`, `sync_evidence.rs`, `sync_reconciliation.rs`, `terminal_sequence.rs`. Import is inert and cannot approve or move money.

Reconciliation rule: synchronisation reader labels imported observation coverage independently from downstream financial commitment; direct owner interfaces are exactly terminal_sequence.rs, replay_detection.rs, missing_transaction.rs, out_of_order_transaction.rs, offline_taking.rs, sync_evidence.rs, sync_reconciliation.rs. Merely importing the facade has no effects.

Exact direct planned child contracts: `missing_transaction.rs.md`, `offline_taking.rs.md`, `out_of_order_transaction.rs.md`, `replay_detection.rs.md`, `sync_evidence.rs.md`, `sync_reconciliation.rs.md`, `terminal_sequence.rs.md`.

# Integration

```text
qualified scoped till and offline observations
   ↓
pos / synchronisation module surface
   ↓
owned till evidence and independently verified consumers
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible pos / synchronisation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DuplicateConflict`, `SessionUnqualified`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `DeviceId`, `TransactionId`, `OperationId`, `BookScope`, `SessionRef`, `Amount`, `Currency`, `SyncReceipt`, `DomainReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): One recorded transport acknowledgement lacks a stock or ledger receipt; show transport observed and downstream effect unknown, no resend.

Case trace: [r](../../../PAYMENTS-ACCEPTANCE-158.md#r).

Apply [R](../../../PAYMENTS-ACCEPTANCE-158.md#r) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
