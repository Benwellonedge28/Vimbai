# Ownership

This file owns the retry module surface contract for Notifications `retry`. The planned target `src/retry/mod.rs` appears in the [pinned master](../../NOTIFICATIONS-DESIGN.md) at source line 1332.

Exact owning design pin: [rust/crates/platform/notifications/NOTIFICATIONS-DESIGN.md:1332](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/notifications/NOTIFICATIONS-DESIGN.md#L1332).

# Does not own

This file does not own report approval or issuance, Accounting, ledger posting, actual business decisions, recipient permissions, or delivery claims not backed by the qualified provider.

# Invariants

Durable intent and original identity anchor all retries. Unknown reply resolves from original ID; a callback is accepted only with independently qualified provider, expected recipient and payload revision. A successful inbox write is not an external receipt. Cancelled or expired work must not be replayed as an authorized send. Expose only declared child interfaces: `backoff_binding.rs`, `fallback_authorisation.rs`, `fallback_channel.rs`, `fallback_eligibility.rs`, `fallback_execution.rs`, `fallback_loop_guard.rs`, `fallback_policy.rs`, `fallback_privacy_guard.rs`, `fallback_provider.rs`, `fallback_receipt.rs`, `jitter_binding.rs`, `permanent_failure.rs`, `retry_budget.rs`, `retry_eligibility.rs`, `retry_exhaustion.rs`, `retry_history.rs`, `retry_policy.rs`, `retry_schedule.rs`, `temporary_failure.rs`, `uncertain_outcome.rs`. Import does not render, publish, transmit or grant access.

**File-specific invariant:** Retry interface exposes named policy, timing, budget and observation types as local descriptors; module import does not schedule or resend anything. Direct owner-local child contracts: `backoff_binding.rs.md`, `jitter_binding.rs.md`, `permanent_failure.rs.md`, `retry_budget.rs.md`, `retry_eligibility.rs.md`, `retry_exhaustion.rs.md`, `retry_history.rs.md`, `retry_policy.rs.md`, `retry_schedule.rs.md`, `temporary_failure.rs.md`, `uncertain_outcome.rs.md`.

# Integration

```text
qualified notification intent and owner responses
   ↓
retry module surface
   ↓
durable delivery state and verified recipient review
```

Require qualified audience, exact owner evidence and stable edition; policy authorization, provider acknowledgments and durable outcome are separate states.

# Scalability

No semantic limit is imposed on eligible retry module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** A fixture retry history lists an uncertain attempt and retry schedule descriptor, but no owner delivery evidence. View preserves unknown outcome and no automatic dispatch.

Original acceptance trace: `rust/crates/platform/notifications/NOTIFICATIONS-ACCEPTANCE-155.md#n`. This is design qualification only; execution and owner acceptance remain NotRun.
