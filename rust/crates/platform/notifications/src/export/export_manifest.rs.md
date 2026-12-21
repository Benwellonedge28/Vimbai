<!-- Export Manifest; planned design only, no implementation claimed. -->

# Ownership

This file owns the export manifest contract for Notifications `export`. The pinned owner design declares `src/export/export_manifest.rs` at line 2962.

# Does not own

This file does not own domain action, publication approval, financial processing or authorization grants. Only qualified sender/provider evidence can support an external delivery outcome.

# Invariants

Separate notice, per-recipient inbox record and delivery effect. Validate current category/route edition and retain consent and compatibility boundaries; a legacy sent inbox copy does not prove external delivery. Carry export manifest with the exact qualified import record. Do not infer another scope, source revision or owner outcome.

# Integration

~~~text
qualified request, notice definitions and historical records
   ↓
Export Manifest
   ↓
versioned notification and inbox services
~~~

# Scalability

No semantic limit is imposed on eligible export manifest work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SchemaUnavailable`, `CategoryConflict`, `MigrationBlocked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `NotificationId`, `Scope`, `OriginRef`, `SchemaEdition`, `Category`, `RecipientRef`, `LegacyStatus`, `Version`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Migrate private inbox copies with original IDs and owner links. Legacy sent label remains visible in history but cannot become verified external delivery without separately backed evidence. At the export manifest boundary, verify that carry export manifest with the exact qualified import record. Record unfinished coverage separately.
