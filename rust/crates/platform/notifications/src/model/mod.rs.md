# Ownership

This file owns the model module surface contract for Notifications `model`. The planned target `src/model/mod.rs` appears in the [pinned master](../../NOTIFICATIONS-DESIGN.md) at pinned source line 433.

# Does not own

This file does not own domain action, publication approval, financial processing or authorization grants. Only qualified sender/provider evidence can support an external delivery outcome.

# Invariants

Separate notice, per-recipient inbox record and delivery effect. Validate current category/route edition and retain consent and compatibility boundaries; a legacy sent inbox copy does not prove external delivery. Expose only declared child interfaces: `notification.rs`, `notification_channel.rs`, `notification_content.rs`, `notification_context.rs`, `notification_delivery.rs`, `notification_evidence.rs`, `notification_preference.rs`, `notification_priority.rs`, `notification_receipt.rs`, `notification_recipient.rs`, `notification_request.rs`, `notification_schedule.rs`, `notification_template.rs`, `notification_type.rs`. Import does not render, publish, transmit or grant access.

Model inbox copy, recipient ownership and external status independently, including legacy sent label provenance.

# Integration

```text
qualified request, notice definitions and historical records
   ↓
model module surface
   ↓
versioned notification and inbox services
```

Preserve original scoped operation intent and qualified evidence; accepted delivery, durable source mutation, reader observation and downstream application are different.

# Scalability

No semantic limit is imposed on eligible model module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SchemaUnavailable`, `CategoryConflict`, `MigrationBlocked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `NotificationId`, `Scope`, `OriginRef`, `SchemaEdition`, `Category`, `RecipientRef`, `LegacyStatus`, `Version`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): One old inbox copy shows legacy sent and no actual transport observation; canonical status remains unconfirmed without deleting label history.

Original acceptance context: Apply [K](../../NOTIFICATIONS-ACCEPTANCE-156.md#k) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
