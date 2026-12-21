# Ownership

This file owns the alert binding module surface contract for Notifications `alert_binding`. The planned target `src/alert_binding/mod.rs` appears in the [pinned master](../../NOTIFICATIONS-DESIGN.md) at source line 1881.

# Does not own

This file does not own domain action, publication approval, financial processing or authorization grants. Only qualified sender/provider evidence can support an external delivery outcome.

# Invariants

A notice, user action descriptor and navigation link grant no approval, posting, payments or execution. Action revalidates session, target scope and audience. An inferred priority, reminder or intelligence signal cannot authorize autonomous change. Expose only declared child interfaces: `alert_assignment_binding.rs`, `alert_delivery_receipt.rs`, `alert_escalation_binding.rs`, `alert_notification_request.rs`, `alert_reference.rs`, `alert_reminder_binding.rs`, `alert_reopening_binding.rs`, `alert_resolution_binding.rs`, `alert_severity_binding.rs`. Import does not render, publish, transmit or grant access.

Preserve alert source reference, severity edition, and observed resolution separately from notification receipt.

# Integration

```text
qualified source-domain notice evidence
   ↓
alert binding module surface
   ↓
inert navigation and independently authorized downstream controllers
```

Preserve original scoped operation intent and qualified evidence; accepted delivery, durable source mutation, reader observation and downstream application are different.

# Scalability

No semantic limit is imposed on eligible alert binding module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ActionDenied`, `UnqualifiedSource`, `ReceiptMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `NoticeRef`, `SourceOwner`, `Scope`, `ActionKind`, `DecisionRef`, `ReceiptKind`, `SubjectRev`, `NoticeStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Alert A remains open when an inbox receipt R for A exists but the alert owner has not supplied a resolution record.

Apply [Q](../../NOTIFICATIONS-ACCEPTANCE-156.md#q) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
