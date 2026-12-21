# Ownership

This file owns the notification state contract for Notifications `lifecycle`. The planned target `src/lifecycle/notification_state.rs` appears in the [pinned master](../../NOTIFICATIONS-DESIGN.md) at pinned source line 833.

# Does not own

This file does not own domain action, publication approval, financial processing or authorization grants. Only qualified sender/provider evidence can support an external delivery outcome.

# Invariants

Separate notice, per-recipient inbox record and delivery effect. Validate current category/route edition and retain consent and compatibility boundaries; a legacy sent inbox copy does not prove external delivery. Carry notification state with the exact qualified lifecycle record. Do not infer another scope, source revision or owner outcome.

Advance lifecycle only from its typed matching evidence and preserve old edition history.

# Integration

```text
qualified request, notice definitions and historical records
   ↓
notification state
   ↓
versioned notification and inbox services
```

Preserve original scoped operation intent and qualified evidence; accepted delivery, durable source mutation, reader observation and downstream application are different.

# Scalability

No semantic limit is imposed on eligible notification state work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SchemaUnavailable`, `CategoryConflict`, `MigrationBlocked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `NotificationId`, `Scope`, `OriginRef`, `SchemaEdition`, `Category`, `RecipientRef`, `LegacyStatus`, `Version`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Staged E1 and rendered E2 appear concurrently; reading current projection must not overwrite E1 staging or label either delivered.

Shared acceptance context: Apply [K](../../NOTIFICATIONS-ACCEPTANCE-156.md#k) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
