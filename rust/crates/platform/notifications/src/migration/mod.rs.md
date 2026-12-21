<!-- Src Migration module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named migration module interfaces, including `historical_evidence_preservation.rs`, `legacy_action_url.rs`, `legacy_delivery_evidence.rs`, `legacy_email_batching.rs`, `legacy_expiration.rs`, `legacy_metadata.rs`, `legacy_preference.rs`, `legacy_priority.rs`, `legacy_quiet_hours.rs`, `legacy_recipient_copy.rs`, `legacy_recipient_list.rs`, `legacy_schedule.rs`, `legacy_status.rs`, `legacy_template.rs`, `legacy_workflow_mapping.rs`, `migration_receipt.rs`, `migration_validation.rs`. The pinned owner design declares `src/migration/mod.rs` at line 3045.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Separate notice, per-recipient inbox record and delivery effect. Validate current category/route edition and retain consent and compatibility boundaries; a legacy sent inbox copy does not prove external delivery. Expose only declared child interfaces: `historical_evidence_preservation.rs`, `legacy_action_url.rs`, `legacy_channel.rs`, `legacy_delivery_evidence.rs`, `legacy_email_batching.rs`, `legacy_expiration.rs`, `legacy_metadata.rs`, `legacy_notification.rs`, `legacy_notification_type.rs`, `legacy_preference.rs`, `legacy_priority.rs`, `legacy_quiet_hours.rs`, `legacy_recipient_copy.rs`, `legacy_recipient_list.rs`, `legacy_schedule.rs`, `legacy_sender.rs`, `legacy_status.rs`, `legacy_template.rs`, `legacy_workflow_mapping.rs`, `migration_receipt.rs`, `migration_validation.rs`. Import does not render, publish, transmit or grant access. Expose each previously verified child interface only in its declared role: `historical_evidence_preservation.rs`, `legacy_action_url.rs`, `legacy_delivery_evidence.rs`, `legacy_email_batching.rs`, `legacy_expiration.rs`, `legacy_metadata.rs`, `legacy_preference.rs`, `legacy_priority.rs`, `legacy_quiet_hours.rs`, `legacy_recipient_copy.rs`, `legacy_recipient_list.rs`, `legacy_schedule.rs`, `legacy_status.rs`, `legacy_template.rs`, `legacy_workflow_mapping.rs`, `migration_receipt.rs`, `migration_validation.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified request, notice definitions and historical records
   ↓
Src Migration module boundary
   ↓
versioned notification and inbox services
~~~

# Scalability

No semantic limit is imposed on eligible migration module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SchemaUnavailable`, `CategoryConflict`, `MigrationBlocked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `NotificationId`, `Scope`, `OriginRef`, `SchemaEdition`, `Category`, `RecipientRef`, `LegacyStatus`, `Version`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Migrate private inbox copies with original IDs and owner links. Legacy sent label remains visible in history but cannot become verified external delivery without separately backed evidence. In a synthetic composition fixture, import each previously qualified child (`historical_evidence_preservation.rs`, `legacy_action_url.rs`, `legacy_delivery_evidence.rs`, `legacy_email_batching.rs`, `legacy_expiration.rs`, `legacy_metadata.rs`, `legacy_preference.rs`, `legacy_priority.rs`, `legacy_quiet_hours.rs`, `legacy_recipient_copy.rs`, `legacy_recipient_list.rs`, `legacy_schedule.rs`, `legacy_status.rs`, `legacy_template.rs`, `legacy_workflow_mapping.rs`, `migration_receipt.rs`, `migration_validation.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
