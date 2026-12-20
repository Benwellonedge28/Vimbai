<!-- Notifications registration validation; planned design only, no implementation claimed. -->

# Ownership

This file owns the registration validation contract for Notifications `registry/registration`. The planned target `src/registry/registration/registration_validation.rs` appears in the pinned master at source line 489.

# Does not own

This file does not own domain action, publication approval, financial processing or authorization grants. Only qualified sender/provider evidence can support an external delivery outcome; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Separate notice, per-recipient inbox record and delivery effect. Validate current category/route edition and retain consent and compatibility boundaries; a legacy sent inbox copy does not prove external delivery. Validate registration validation against named owner and approved requirements; integrity, scope, authenticity and completeness are separate results.

# Integration

~~~text
qualified request, notice definitions and historical records
   ↓
Notifications registration validation
   ↓
versioned notification and inbox services
~~~

# Scalability

No semantic limit is imposed on eligible registration validation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SchemaUnavailable`, `CategoryConflict`, `MigrationBlocked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `NotificationId`, `Scope`, `OriginRef`, `SchemaEdition`, `Category`, `RecipientRef`, `LegacyStatus`, `Version`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Migrate private inbox copies with original IDs and owner links. Legacy sent label remains visible in history but cannot become verified external delivery without separately backed evidence. Separately verify this registration validation read model reports unavailable rather than making an unqualified owner result appear complete.
