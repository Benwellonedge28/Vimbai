# Ownership

This file owns the pos / terminals module surface contract for Payments `pos/terminals`. The planned target `src/pos/terminals/mod.rs` appears in the [pinned master](../../../PAYMENTS-DESIGN.md) at source line 643.

Exact repository placement verified against [pinned master](../../../PAYMENTS-DESIGN.md) line 643 for `rust/crates/domains/payments/src/pos/terminals/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own payment authorization, instructions, capture, custody, execution, refunds or settlement as external actions; it records independently observed facts only. Accounting and Ledger Services own recognition and posting.

# Invariants

POS ingest, sync accepted, payment evidence, stock acceptance and posting are not the same. Never mint a journal ID, count inventory by assumed movement, or treat unknown terminal state as proof of authority. Replay scoped transaction once. Expose declared child interfaces: `mobile_terminal.rs`, `physical_terminal.rs`, `self_service_terminal.rs`, `terminal_reference.rs`, `terminal_status.rs`, `virtual_terminal.rs`. Import is inert and cannot approve or move money.

Reconciliation rule: terminal registry retains opaque terminal reference and external observation edition rather than treating display labels as identity; direct owner interfaces are exactly terminal_reference.rs, physical_terminal.rs, mobile_terminal.rs, virtual_terminal.rs, self_service_terminal.rs, terminal_status.rs. Merely importing the facade has no effects.

Exact direct planned child contracts: `mobile_terminal.rs.md`, `physical_terminal.rs.md`, `self_service_terminal.rs.md`, `terminal_reference.rs.md`, `terminal_status.rs.md`, `virtual_terminal.rs.md`.

# Integration

```text
qualified scoped till and offline observations
   ↓
pos / terminals module surface
   ↓
owned till evidence and independently verified consumers
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible pos / terminals module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DuplicateConflict`, `SessionUnqualified`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `DeviceId`, `TransactionId`, `OperationId`, `BookScope`, `SessionRef`, `Amount`, `Currency`, `SyncReceipt`, `DomainReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two synthetic terminal records share alias T with distinct source IDs; reader preserves both and does not provision or connect.

Case trace: [r](../../../PAYMENTS-ACCEPTANCE-158.md#r).

Apply [R](../../../PAYMENTS-ACCEPTANCE-158.md#r) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
