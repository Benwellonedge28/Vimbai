# Ownership

This file owns the suppression module surface contract for Notifications `suppression`. The planned target `src/suppression/mod.rs` appears in the [pinned master](../../NOTIFICATIONS-DESIGN.md) at source line 1700.

Exact repository placement verified against [pinned master](../../NOTIFICATIONS-DESIGN.md) line 1700 for `rust/crates/platform/notifications/src/suppression/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own domain action, publication approval, financial processing or authorization grants. Only qualified sender/provider evidence can support an external delivery outcome.

# Invariants

Resolve consent, scope, entitlement and channel preferences independently; apply lawful operator-configured rules without inventing permission. Quiet-hour periods and future resumption bind zone and explicit clock policy. Do not send to a fallback channel without approval. Expose only declared child interfaces: `channel_frequency.rs`, `frequency_budget.rs`, `frequency_deferral.rs`, `frequency_evaluation.rs`, `frequency_evidence.rs`, `frequency_policy.rs`, `mandatory_exception.rs`, `muted_category.rs`, `muted_source.rs`, `muted_subject.rs`, `organisation_frequency.rs`, `recipient_frequency.rs`, `source_frequency.rs`, `suppression_context.rs`, `suppression_expiration.rs`, `suppression_history.rs`, `suppression_policy.rs`, `suppression_reason.rs`, `suppression_window.rs`. Import does not render, publish, transmit or grant access.

Reconciliation rule: The future inert facade exposes exactly these declared child interface descriptors: mandatory_exception.rs, muted_category.rs, muted_source.rs, muted_subject.rs, suppression_context.rs, suppression_expiration.rs, suppression_history.rs, suppression_policy.rs, suppression_reason.rs, suppression_window.rs. Suppression descriptors separate declared mute references, recorded reasons, historical snapshots and exception metadata. No import or enumeration performs an operation, grants rights or migrates active source.

Exact direct planned child contracts: `mandatory_exception.rs.md`, `muted_category.rs.md`, `muted_source.rs.md`, `muted_subject.rs.md`, `suppression_context.rs.md`, `suppression_expiration.rs.md`, `suppression_history.rs.md`, `suppression_policy.rs.md`, `suppression_reason.rs.md`, `suppression_window.rs.md`.

# Integration

```text
approved preferences and qualified communication policy
   ↓
suppression module surface
   ↓
authorized presentation and delivery decision
```

Preserve original scoped operation intent and qualified evidence; accepted delivery, durable source mutation, reader observation and downstream application are different.

# Scalability

No semantic limit is imposed on eligible suppression module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ConsentMissing`, `PolicyAmbiguous`, `Deferred`, `ChannelDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `RecipientRef`, `Scope`, `PolicyEdition`, `PreferenceEdition`, `ChannelRef`, `Zone`, `ScheduleCutoff`, `Decision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two synthetic record entries carry distinct mute categories and exact reason labels; no notification is created, muted or disclosed.

Case trace: [n](../../NOTIFICATIONS-ACCEPTANCE-156.md#n).

Apply [N](../../NOTIFICATIONS-ACCEPTANCE-156.md#n) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
