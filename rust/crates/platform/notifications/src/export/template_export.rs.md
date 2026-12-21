# Ownership

This file owns the template export contract for Notifications `export`. The planned target `src/export/template_export.rs` appears in the [pinned master](../../NOTIFICATIONS-DESIGN.md) at source line 2960.

Exact repository placement verified against [pinned master](../../NOTIFICATIONS-DESIGN.md) line 2960 for `rust/crates/platform/notifications/src/export/template_export.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own domain action, publication approval, financial processing or authorization grants. Only qualified sender/provider evidence can support an external delivery outcome.

# Invariants

Separate notice, per-recipient inbox record and delivery effect. Validate current category/route edition and retain consent and compatibility boundaries; a legacy sent inbox copy does not prove external delivery. The template export carries its output or mapping edition and source values. Rendering never rewrites exact amounts, independent evidence or control status.

Reconciliation rule: Template export metadata preserves template reference and edition independently of notification history or delivery.

# Integration

```text
qualified request, notice definitions and historical records
   ↓
template export
   ↓
versioned notification and inbox services
```

Preserve original scoped operation intent and qualified evidence; accepted delivery, durable source mutation, reader observation and downstream application are different.

# Scalability

No semantic limit is imposed on eligible template export work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SchemaUnavailable`, `CategoryConflict`, `MigrationBlocked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `NotificationId`, `Scope`, `OriginRef`, `SchemaEdition`, `Category`, `RecipientRef`, `LegacyStatus`, `Version`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Template T1/v1 and T1/v2 reference distinct editions; preserve both and do not include a delivery claim.

Case trace: [k](../../NOTIFICATIONS-ACCEPTANCE-156.md#k).

Apply [K](../../NOTIFICATIONS-ACCEPTANCE-156.md#k) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
