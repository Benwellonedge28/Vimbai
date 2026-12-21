<!-- Src Foundation composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src foundation module surface and declared child composition, including `attempt_identity.rs`, `conversation_reference.rs`, `identifiers.rs`, `invariants.rs`, `message_identity.rs`, `provenance.rs`, `recipient_identity.rs`, `scope.rs`, `time.rs`, `version.rs`. The pinned owner design declares `src/foundation/mod.rs` at line 417.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Separate notice, per-recipient inbox record and delivery effect. Validate current category/route edition and retain consent and compatibility boundaries; a legacy sent inbox copy does not prove external delivery. Expose only declared child interfaces: `attempt_identity.rs`, `conversation_reference.rs`, `delivery_identity.rs`, `identifiers.rs`, `invariants.rs`, `message_identity.rs`, `notification_identity.rs`, `provenance.rs`, `recipient_identity.rs`, `scope.rs`, `template_identity.rs`, `time.rs`, `version.rs`. Import does not render, publish, transmit or grant access. Keep the previously verified interfaces `attempt_identity.rs`, `conversation_reference.rs`, `identifiers.rs`, `invariants.rs`, `message_identity.rs`, `provenance.rs`, `recipient_identity.rs`, `scope.rs`, `time.rs`, `version.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
qualified request, notice definitions and historical records
   ↓
Src Foundation composition boundary
   ↓
versioned notification and inbox services
~~~

# Scalability

No semantic limit is imposed on eligible foundation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SchemaUnavailable`, `CategoryConflict`, `MigrationBlocked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `NotificationId`, `Scope`, `OriginRef`, `SchemaEdition`, `Category`, `RecipientRef`, `LegacyStatus`, `Version`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Migrate private inbox copies with original IDs and owner links. Legacy sent label remains visible in history but cannot become verified external delivery without separately backed evidence. Exercise the composition with the verified neighboring interfaces `attempt_identity.rs`, `conversation_reference.rs`, `identifiers.rs`, `invariants.rs`, `message_identity.rs`, `provenance.rs`, `recipient_identity.rs`, `scope.rs`, `time.rs`, `version.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
