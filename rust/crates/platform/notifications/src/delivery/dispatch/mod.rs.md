# Ownership

This file owns the delivery / dispatch module surface contract for Notifications `delivery/dispatch`. The planned target `src/delivery/dispatch/mod.rs` appears in the [pinned master](../../../NOTIFICATIONS-DESIGN.md) at source line 1287.

Exact owning design pin: [rust/crates/platform/notifications/NOTIFICATIONS-DESIGN.md:1287](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/notifications/NOTIFICATIONS-DESIGN.md#L1287).

# Does not own

This file does not own report approval or issuance, Accounting, ledger posting, actual business decisions, recipient permissions, or delivery claims not backed by the qualified provider.

# Invariants

Durable intent and original identity anchor all retries. Unknown reply resolves from original ID; a callback is accepted only with independently qualified provider, expected recipient and payload revision. A successful inbox write is not an external receipt. Cancelled or expired work must not be replayed as an authorized send. Expose only declared child interfaces: `dispatch_cancellation.rs`, `dispatch_claim.rs`, `dispatch_execution.rs`, `dispatch_receipt.rs`, `dispatch_request.rs`, `dispatch_validation.rs`. Import does not render, publish, transmit or grant access.

**File-specific invariant:** The future inert facade enumerates exactly dispatch_cancellation.rs, dispatch_claim.rs, dispatch_execution.rs, dispatch_receipt.rs, dispatch_request.rs, dispatch_validation.rs. Dispatch interface metadata catalogue preserves original notification/attempt identity and historical purpose, request and outcome labels; provider response never proves recipient delivery or business effect. No execution, live authority, communication or credential operation. Direct owner-local child contracts: `dispatch_cancellation.rs.md`, `dispatch_claim.rs.md`, `dispatch_execution.rs.md`, `dispatch_receipt.rs.md`, `dispatch_request.rs.md`, `dispatch_validation.rs.md`.

# Integration

```text
qualified notification intent and owner responses
   ↓
delivery / dispatch module surface
   ↓
durable delivery state and verified recipient review
```

Require qualified audience, exact owner evidence and stable edition; policy authorization, provider acknowledgments and durable outcome are separate states.

# Scalability

No semantic limit is imposed on eligible delivery / dispatch module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnexpectedReceipt`, `OutcomeUnknown`, `Expired`, `PayloadConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `NotificationId`, `DeliveryId`, `OperationId`, `AttemptId`, `Scope`, `Outcome`, `ProviderReceipt`, `CurrentGrant`, `PayloadRevision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [N](../../../NOTIFICATIONS-ACCEPTANCE-155.md#n) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** D1/A1 reported send-attempt with receipt absent, D2 queued label. Keep historical stages and no delivered claim; no external communication.

Original acceptance trace: `rust/crates/platform/notifications/NOTIFICATIONS-ACCEPTANCE-155.md#n`. This is design qualification only; execution and owner acceptance remain NotRun.
