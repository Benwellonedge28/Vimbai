# Ownership

This file owns the lifecycle module surface contract for Notifications `lifecycle`. The planned target `src/lifecycle/mod.rs` appears in the [pinned master](../../NOTIFICATIONS-DESIGN.md) at pinned source line 832.

# Does not own

This file does not own domain action, publication approval, financial processing or authorization grants. Only qualified sender/provider evidence can support an external delivery outcome.

# Invariants

Separate notice, per-recipient inbox record and delivery effect. Validate current category/route edition and retain consent and compatibility boundaries; a legacy sent inbox copy does not prove external delivery. Expose only declared child interfaces: `acceptance.rs`, `archival.rs`, `cancellation.rs`, `delivery.rs`, `dispatch.rs`, `expiration.rs`, `lifecycle_policy.rs`, `lifecycle_verification.rs`, `notification_state.rs`, `queuing.rs`, `scheduling.rs`, `state_transition.rs`, `transition_guard.rs`, `transition_history.rs`. Import does not render, publish, transmit or grant access.

Separate materialization, recipient state and owner-confirmed delivery from workflow effects.

# Integration

```text
qualified request, notice definitions and historical records
   ↓
lifecycle module surface
   ↓
versioned notification and inbox services
```

Preserve original scoped operation intent and qualified evidence; accepted delivery, durable source mutation, reader observation and downstream application are different.

# Scalability

No semantic limit is imposed on eligible lifecycle module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SchemaUnavailable`, `CategoryConflict`, `MigrationBlocked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `NotificationId`, `Scope`, `OriginRef`, `SchemaEdition`, `Category`, `RecipientRef`, `LegacyStatus`, `Version`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A generated draft appears in the test inbox only after persistence and keeps engine workflow status unchanged.

Shared acceptance context: Apply [K](../../NOTIFICATIONS-ACCEPTANCE-156.md#k) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
