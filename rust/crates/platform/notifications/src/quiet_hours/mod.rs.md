# Ownership

This file owns the quiet hours module surface contract for Notifications `quiet_hours`. The planned target `src/quiet_hours/mod.rs` appears in the [pinned master](../../NOTIFICATIONS-DESIGN.md) at pinned source line 1591.

# Does not own

This file does not own domain action, publication approval, financial processing or authorization grants. Only qualified sender/provider evidence can support an external delivery outcome.

# Invariants

Resolve consent, scope, entitlement and channel preferences independently; apply lawful operator-configured rules without inventing permission. Quiet-hour periods and future resumption bind zone and explicit clock policy. Do not send to a fallback channel without approval. Expose only declared child interfaces: `daylight_saving_binding.rs`, `deferred_delivery.rs`, `overnight_window.rs`, `permitted_override.rs`, `quiet_hours_evaluation.rs`, `quiet_hours_evidence.rs`, `quiet_hours_policy.rs`, `quiet_hours_window.rs`, `recurring_window.rs`, `timezone_binding.rs`. Import does not render, publish, transmit or grant access.

Resolve recipient-local scheduling evidence independently of transport priority.

# Integration

```text
approved preferences and qualified communication policy
   ↓
quiet hours module surface
   ↓
authorized presentation and delivery decision
```

Preserve original scoped operation intent and qualified evidence; accepted delivery, durable source mutation, reader observation and downstream application are different.

# Scalability

No semantic limit is imposed on eligible quiet hours module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ConsentMissing`, `PolicyAmbiguous`, `Deferred`, `ChannelDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `RecipientRef`, `Scope`, `PolicyEdition`, `PreferenceEdition`, `ChannelRef`, `Zone`, `ScheduleCutoff`, `Decision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two recipients with different configured local zones see same notice respectively quiet-deferred and ordinarily eligible; neither is marked sent.

Original acceptance context: Apply [N](../../NOTIFICATIONS-ACCEPTANCE-156.md#n) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
