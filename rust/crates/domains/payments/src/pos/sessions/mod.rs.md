# Ownership

This file owns the pos / sessions module surface contract for Payments `pos/sessions`. The planned target `src/pos/sessions/mod.rs` appears in the [pinned master](../../../PAYMENTS-DESIGN.md) at source line 676.

Exact repository placement verified against [pinned master](../../../PAYMENTS-DESIGN.md) line 676 for `rust/crates/domains/payments/src/pos/sessions/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own payment authorization, instructions, capture, custody, execution, refunds or settlement as external actions; it records independently observed facts only. Accounting and Ledger Services own recognition and posting.

# Invariants

POS ingest, sync accepted, payment evidence, stock acceptance and posting are not the same. Never mint a journal ID, count inventory by assumed movement, or treat unknown terminal state as proof of authority. Replay scoped transaction once. Expose declared child interfaces: `cashier_binding.rs`, `session_closing.rs`, `session_opening.rs`, `session_reconciliation.rs`, `session_takings.rs`, `terminal_session.rs`. Import is inert and cannot approve or move money.

Reconciliation rule: session record surface preserves original session and observed open/close metadata; no live interaction; direct owner interfaces are exactly terminal_session.rs, cashier_binding.rs, session_opening.rs, session_takings.rs, session_closing.rs, session_reconciliation.rs. Merely importing the facade has no effects.

Exact direct planned child contracts: `cashier_binding.rs.md`, `session_closing.rs.md`, `session_opening.rs.md`, `session_reconciliation.rs.md`, `session_takings.rs.md`, `terminal_session.rs.md`.

# Integration

```text
qualified scoped till and offline observations
   ↓
pos / sessions module surface
   ↓
owned till evidence and independently verified consumers
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible pos / sessions module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DuplicateConflict`, `SessionUnqualified`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `DeviceId`, `TransactionId`, `OperationId`, `BookScope`, `SessionRef`, `Amount`, `Currency`, `SyncReceipt`, `DomainReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Sessions S1 and S2 share register label but distinct opening and closing observation IDs; show closed versus incomplete separately.

Case trace: [r](../../../PAYMENTS-ACCEPTANCE-158.md#r).

Apply [R](../../../PAYMENTS-ACCEPTANCE-158.md#r) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
