<!-- Src Retention composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src retention module surface and declared child composition, including `archive_manifest.rs`, `archive_verification.rs`, `authorised_removal.rs`, `evidence_dependency.rs`, `expiration.rs`, `legal_hold_binding.rs`, `recipient_deletion.rs`, `retention_class.rs`, `retention_context.rs`, `retention_eligibility.rs`, `retention_evidence.rs`, `retention_policy.rs`, `template_revision_archive.rs`. The pinned owner design declares `src/retention/mod.rs` at line 2724.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

An inbox record is owned by its qualified recipient. Read, archive, delete and retained evidence are different effects. Do not expose another recipient's count, record or protected payload through pagination, diagnostics or cache. Expose only declared child interfaces: `archive_manifest.rs`, `archive_retrieval.rs`, `archive_storage_binding.rs`, `archive_verification.rs`, `authorised_removal.rs`, `delivery_archive.rs`, `evidence_dependency.rs`, `expiration.rs`, `legal_hold_binding.rs`, `notification_archive.rs`, `recipient_deletion.rs`, `retention_class.rs`, `retention_context.rs`, `retention_eligibility.rs`, `retention_evidence.rs`, `retention_policy.rs`, `template_revision_archive.rs`. Import does not render, publish, transmit or grant access. Keep the previously verified interfaces `archive_manifest.rs`, `archive_verification.rs`, `authorised_removal.rs`, `evidence_dependency.rs`, `expiration.rs`, `legal_hold_binding.rs`, `recipient_deletion.rs`, `retention_class.rs`, `retention_context.rs`, `retention_eligibility.rs`, `retention_evidence.rs`, `retention_policy.rs`, `template_revision_archive.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
scoped per-recipient records and current authorization
   ↓
Src Retention composition boundary
   ↓
private inbox views and audit evidence
~~~

# Scalability

No semantic limit is imposed on eligible retention module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RecipientMismatch`, `RetentionHeld`, `ScopeRevoked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `NotificationId`, `RecipientId`, `Scope`, `ReadState`, `ArchiveState`, `RetentionPolicy`, `Snapshot`, `Cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A notice addressed to two people creates two scoped copies. Reading or deleting one does not update the other's state, and a hold prevents unauthorized disposition. Exercise the composition with the verified neighboring interfaces `archive_manifest.rs`, `archive_verification.rs`, `authorised_removal.rs`, `evidence_dependency.rs`, `expiration.rs`, `legal_hold_binding.rs`, `recipient_deletion.rs`, `retention_class.rs`, `retention_context.rs`, `retention_eligibility.rs`, `retention_evidence.rs`, `retention_policy.rs`, `template_revision_archive.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
