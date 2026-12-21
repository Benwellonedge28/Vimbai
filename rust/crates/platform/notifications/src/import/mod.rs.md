# Ownership

This file owns the import module surface contract for Notifications `import`. The planned target `src/import/mod.rs` appears in the [pinned master](../../NOTIFICATIONS-DESIGN.md) at source line 2956.

Exact planned location: [pinned master](../../NOTIFICATIONS-DESIGN.md) line 2944; design only, not implementation or execution evidence.

# Does not own

This file does not own domain action, publication approval, financial processing or authorization grants. Only qualified sender/provider evidence can support an external delivery outcome.

# Invariants

Separate notice, per-recipient inbox record and delivery effect. Validate current category/route edition and retain consent and compatibility boundaries; a legacy sent inbox copy does not prove external delivery. Expose only declared child interfaces: `delivery_evidence_export.rs`, `disclosure_binding.rs`, `export_manifest.rs`, `export_receipt.rs`, `identity_conflict.rs`, `import_manifest.rs`, `import_receipt.rs`, `import_validation.rs`, `inbox_export.rs`, `notification_history_export.rs`, `notification_history_import.rs`, `preference_export.rs`, `preference_import.rs`, `provenance_validation.rs`, `subscription_import.rs`, `template_export.rs`, `template_import.rs`. Import does not render, publish, transmit or grant access.

Reconciliation rule: Import records retain source notice identity and mapping status without implicit receipt creation. Exact direct child contracts: `identity_conflict.rs`, `import_manifest.rs`, `import_receipt.rs`, `import_validation.rs`, `notification_history_import.rs`, `preference_import.rs`, `provenance_validation.rs`, `subscription_import.rs`, `template_import.rs`.

# Integration

```text
qualified request, notice definitions and historical records
   ↓
import module surface
   ↓
versioned notification and inbox services
```

Preserve original scoped operation intent and qualified evidence; accepted delivery, durable source mutation, reader observation and downstream application are different.

# Scalability

No semantic limit is imposed on eligible import module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SchemaUnavailable`, `CategoryConflict`, `MigrationBlocked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `NotificationId`, `Scope`, `OriginRef`, `SchemaEdition`, `Category`, `RecipientRef`, `LegacyStatus`, `Version`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Imported N1 mapped to different local N2; mark discrepancy and leave receipts unchanged.

Apply [K](../../NOTIFICATIONS-ACCEPTANCE-156.md#k) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
