# Ownership

This file owns the offline module surface contract for Notifications `offline`. The planned target `src/offline/mod.rs` appears in the [pinned master](../../NOTIFICATIONS-DESIGN.md) at source line 2260.

# Does not own

This file does not own report approval or issuance, Accounting, ledger posting, actual business decisions, recipient permissions, or delivery claims not backed by the qualified provider.

# Invariants

Separate source event, content render, permission, durable delivery intent and requested dispatch. Require individualized delivery state for fanout and recheck scope on offline resume. Candidate text and simulations cannot send communications. Expose only declared child interfaces: `deferred_external_delivery.rs`, `deferred_recipient_resolution.rs`, `local_delivery_binding.rs`, `local_inbox.rs`, `local_notification_generation.rs`, `local_preference_state.rs`, `local_read_state.rs`, `local_reminder_binding.rs`, `offline_authority_binding.rs`, `offline_expiration.rs`, `offline_notification_context.rs`, `reconnect_reconciliation.rs`, `synchronisation_binding.rs`. Import does not render, publish, transmit or grant access.

Provisional local notice state remains separate from independently qualified owner receipt until reconciliation evidence is supplied.

# Integration

```text
approved outgoing communication description
   ↓
offline module surface
   ↓
authorized notification candidate and deferred handoff
```

Require qualified audience, exact owner evidence and stable edition; policy authorization, provider acknowledgments and durable outcome are separate states.

# Scalability

No semantic limit is imposed on eligible offline module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InputIncomplete`, `SourceScopeMismatch`, `AuthorityRevoked`, `IntentUncommitted`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `NotificationId`, `PayloadEdition`, `OriginRef`, `IntentId`, `Scope`, `ChannelPlan`, `RecipientRef`, `ApprovalReceipt`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A locally recorded notice L1 is pending and has no receipt; offline view shows pending and does not manufacture delivered status.

Apply [Q](../../NOTIFICATIONS-ACCEPTANCE-155.md#q) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
