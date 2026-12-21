<!-- Src Compatibility interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `compatibility_verification.rs`, `contract_version.rs`, `deprecation.rs`, `legacy_channel_mapping.rs`, `legacy_inbox_contract.rs`, `legacy_notification_contract.rs`, `legacy_notification_exports.rs`, `legacy_preference_contract.rs`, `legacy_service_routes.rs`, `legacy_statistics_response.rs`, `legacy_status_mapping.rs`, `legacy_template_contract.rs`. The pinned owner design declares `src/compatibility/mod.rs` at line 3081.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Separate notice, per-recipient inbox record and delivery effect. Validate current category/route edition and retain consent and compatibility boundaries; a legacy sent inbox copy does not prove external delivery. Expose only declared child interfaces: `compatibility_verification.rs`, `contract_version.rs`, `deprecation.rs`, `legacy_channel_mapping.rs`, `legacy_inbox_contract.rs`, `legacy_notification_contract.rs`, `legacy_notification_exports.rs`, `legacy_preference_contract.rs`, `legacy_service_routes.rs`, `legacy_statistics_response.rs`, `legacy_status_mapping.rs`, `legacy_template_contract.rs`. Import does not render, publish, transmit or grant access. Verify the declared composition of these previously qualified child contracts: `compatibility_verification.rs`, `contract_version.rs`, `deprecation.rs`, `legacy_channel_mapping.rs`, `legacy_inbox_contract.rs`, `legacy_notification_contract.rs`, `legacy_notification_exports.rs`, `legacy_preference_contract.rs`, `legacy_service_routes.rs`, `legacy_statistics_response.rs`, `legacy_status_mapping.rs`, `legacy_template_contract.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified request, notice definitions and historical records
   ↓
Src Compatibility interface composition
   ↓
versioned notification and inbox services
~~~

# Scalability

No semantic limit is imposed on eligible compatibility module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SchemaUnavailable`, `CategoryConflict`, `MigrationBlocked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `NotificationId`, `Scope`, `OriginRef`, `SchemaEdition`, `Category`, `RecipientRef`, `LegacyStatus`, `Version`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Migrate private inbox copies with original IDs and owner links. Legacy sent label remains visible in history but cannot become verified external delivery without separately backed evidence. For this module, compare closure over `compatibility_verification.rs`, `contract_version.rs`, `deprecation.rs`, `legacy_channel_mapping.rs`, `legacy_inbox_contract.rs`, `legacy_notification_contract.rs`, `legacy_notification_exports.rs`, `legacy_preference_contract.rs`, `legacy_service_routes.rs`, `legacy_statistics_response.rs`, `legacy_status_mapping.rs`, `legacy_template_contract.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
