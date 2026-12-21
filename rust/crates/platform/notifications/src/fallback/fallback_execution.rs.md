# Ownership

This file owns the fallback execution contract for Notifications `fallback`. The planned target `src/fallback/fallback_execution.rs` appears in the [pinned master](../../NOTIFICATIONS-DESIGN.md) at source line 1353.

Exact owning design pin: [rust/crates/platform/notifications/NOTIFICATIONS-DESIGN.md:1353](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/notifications/NOTIFICATIONS-DESIGN.md#L1353).

# Does not own

This file does not own report approval or issuance, Accounting, ledger posting, actual business decisions, recipient permissions, or delivery claims not backed by the qualified provider.

# Invariants

Durable intent and original identity anchor all retries. Unknown reply resolves from original ID; a callback is accepted only with independently qualified provider, expected recipient and payload revision. A successful inbox write is not an external receipt. Cancelled or expired work must not be replayed as an authorized send. Keep fallback execution pinned to authorized edition, recipient scope and original operation. Record ordered attempts without deriving accepted delivery from addressing, dispatch or a generic receipt.

**File-specific invariant:** Fallback remains blocked when original outcome or current independent channel qualification is unresolved. No implicit resend or weaker route selection.

# Integration

```text
qualified notification intent and owner responses
   ↓
fallback execution
   ↓
durable delivery state and verified recipient review
```

Require qualified audience, exact owner evidence and stable edition; policy authorization, provider acknowledgments and durable outcome are separate states.

# Scalability

No semantic limit is imposed on eligible fallback execution work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnexpectedReceipt`, `OutcomeUnknown`, `Expired`, `PayloadConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `NotificationId`, `DeliveryId`, `OperationId`, `AttemptId`, `Scope`, `Outcome`, `ProviderReceipt`, `CurrentGrant`, `PayloadRevision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [N](../../NOTIFICATIONS-ACCEPTANCE-155.md#n) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Toy first channel outcome Unknown and fallback request present. Expected unresolved/blocked with original retained and no dispatch.

Original acceptance trace: `rust/crates/platform/notifications/NOTIFICATIONS-ACCEPTANCE-155.md#n`. This is design qualification only; execution and owner acceptance remain NotRun.
