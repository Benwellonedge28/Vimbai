# Ownership

This file owns the pos / devices module surface contract for Payments `pos/devices`. The planned target `src/pos/devices/mod.rs` appears in the [pinned master](../../../PAYMENTS-DESIGN.md) at source line 629.

Exact repository placement verified against [pinned master](../../../PAYMENTS-DESIGN.md) line 629 for `rust/crates/domains/payments/src/pos/devices/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own payment authorization, instructions, capture, custody, execution, refunds or settlement as external actions; it records independently observed facts only. Accounting and Ledger Services own recognition and posting.

# Invariants

POS ingest, sync accepted, payment evidence, stock acceptance and posting are not the same. Never mint a journal ID, count inventory by assumed movement, or treat unknown terminal state as proof of authority. Replay scoped transaction once. Expose declared child interfaces: `device_activation.rs`, `device_assignment.rs`, `device_capabilities.rs`, `device_configuration.rs`, `device_history.rs`, `device_identity.rs`, `device_registration.rs`, `device_registry.rs`, `device_revocation.rs`, `device_status.rs`, `device_suspension.rs`. Import is inert and cannot approve or move money.

Reconciliation rule: device catalogue exposes opaque registered-device references and recorded status only; no provisioning or credential handling; direct owner interfaces are exactly device_registry.rs, device_identity.rs, device_registration.rs, device_configuration.rs, device_status.rs, device_capabilities.rs, device_assignment.rs, device_activation.rs, device_suspension.rs, device_revocation.rs, device_history.rs. Merely importing the facade has no effects.

Exact direct planned child contracts: `device_activation.rs.md`, `device_assignment.rs.md`, `device_capabilities.rs.md`, `device_configuration.rs.md`, `device_history.rs.md`, `device_identity.rs.md`, `device_registration.rs.md`, `device_registry.rs.md`, `device_revocation.rs.md`, `device_status.rs.md`, `device_suspension.rs.md`.

# Integration

```text
qualified scoped till and offline observations
   ↓
pos / devices module surface
   ↓
owned till evidence and independently verified consumers
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible pos / devices module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DuplicateConflict`, `SessionUnqualified`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `DeviceId`, `TransactionId`, `OperationId`, `BookScope`, `SessionRef`, `Amount`, `Currency`, `SyncReceipt`, `DomainReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Fixtures D1 and D2 share a nickname but distinct opaque IDs and lifecycle statuses; reader preserves both and does not connect to a device.

Case trace: [r](../../../PAYMENTS-ACCEPTANCE-158.md#r).

Apply [R](../../../PAYMENTS-ACCEPTANCE-158.md#r) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
