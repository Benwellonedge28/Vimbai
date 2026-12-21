# Ownership

This file owns the inbox export contract for Notifications `export`. The planned target `src/export/inbox_export.rs` appears in the [pinned master](../../NOTIFICATIONS-DESIGN.md) at source line 2957.

Exact repository placement verified against [pinned master](../../NOTIFICATIONS-DESIGN.md) line 2957 for `rust/crates/platform/notifications/src/export/inbox_export.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own domain action, publication approval, financial processing or authorization grants. Only qualified sender/provider evidence can support an external delivery outcome.

# Invariants

Separate notice, per-recipient inbox record and delivery effect. Validate current category/route edition and retain consent and compatibility boundaries; a legacy sent inbox copy does not prove external delivery. Carry inbox export with the exact qualified export record. Do not infer another scope, source revision or owner outcome.

Reconciliation rule: An inbox export descriptor is an inert snapshot selection of exact revision and declared record IDs, not actual disclosure.

# Integration

```text
qualified request, notice definitions and historical records
   ↓
inbox export
   ↓
versioned notification and inbox services
```

Preserve original scoped operation intent and qualified evidence; accepted delivery, durable source mutation, reader observation and downstream application are different.

# Scalability

No semantic limit is imposed on eligible inbox export work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SchemaUnavailable`, `CategoryConflict`, `MigrationBlocked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `NotificationId`, `Scope`, `OriginRef`, `SchemaEdition`, `Category`, `RecipientRef`, `LegacyStatus`, `Version`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Synthetic inbox I1/v1 has descriptors N1,N2; I1/v2 adds N3. Requested v1 manifest lists N1,N2 only; no file is produced.

Case trace: [k](../../NOTIFICATIONS-ACCEPTANCE-156.md#k).

Apply [K](../../NOTIFICATIONS-ACCEPTANCE-156.md#k) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
