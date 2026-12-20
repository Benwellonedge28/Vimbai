<!-- Src Distribution Channels interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `channel_registry_binding.rs`, `channel_selection.rs`, `email_binding.rs`, `in_app_binding.rs`, `local_export_binding.rs`, `messaging_binding.rs`, `secure_link_binding.rs`, `webhook_binding.rs`. The pinned owner design declares `src/distribution/channels/mod.rs` at line 1928.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

A recipient list or scheduling success is not proof of dispatch, acceptance or delivery. Recheck audience before effect. Use a stable operation and occurrence ID; uncertain outcomes resolve before retries. No real communication is performed by the package. Expose only declared child interfaces: `channel_registry_binding.rs`, `channel_selection.rs`, `email_binding.rs`, `in_app_binding.rs`, `local_export_binding.rs`, `messaging_binding.rs`, `secure_link_binding.rs`, `webhook_binding.rs`. Import does not render, publish, transmit or grant access. Verify the declared composition of these previously qualified child contracts: `channel_registry_binding.rs`, `channel_selection.rs`, `email_binding.rs`, `in_app_binding.rs`, `local_export_binding.rs`, `messaging_binding.rs`, `secure_link_binding.rs`, `webhook_binding.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved report edition and current scoped recipients
   ↓
Src Distribution Channels interface composition
   ↓
qualified delivery handoff and status review
~~~

# Scalability

No semantic limit is imposed on eligible distribution / channels module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthorityRevoked`, `OutcomeUnknown`, `ReceiptMissing`, `ScheduleConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ReportId`, `Edition`, `OperationId`, `RecipientRef`, `Channel`, `PolicyEdition`, `ProviderReceipt`, `Outcome`, `ScheduleOccurrence`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Three approved recipients yield two independently delivered receipts and one provider ACK. Show two delivered and one accepted-unconfirmed; retry original delivery ID without duplicate send. For this module, compare closure over `channel_registry_binding.rs`, `channel_selection.rs`, `email_binding.rs`, `in_app_binding.rs`, `local_export_binding.rs`, `messaging_binding.rs`, `secure_link_binding.rs`, `webhook_binding.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
