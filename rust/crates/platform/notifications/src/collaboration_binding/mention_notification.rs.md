# Ownership

This file owns the mention notification contract for Notifications `collaboration_binding`. The planned target `src/collaboration_binding/mention_notification.rs` appears in the [pinned master](../../NOTIFICATIONS-DESIGN.md) at pinned source line 1954.

# Does not own

This file does not own domain action, publication approval, financial processing or authorization grants. Only qualified sender/provider evidence can support an external delivery outcome.

# Invariants

A notice, user action descriptor and navigation link grant no approval, posting, payments or execution. Action revalidates session, target scope and audience. An inferred priority, reminder or intelligence signal cannot authorize autonomous change. Carry mention notification with the exact qualified collaboration binding record. Do not infer another scope, source revision or owner outcome.

Resolve intended recipient from independent mention identity rather than body text or same-name display.

# Integration

```text
qualified source-domain notice evidence
   ↓
mention notification
   ↓
inert navigation and independently authorized downstream controllers
```

Preserve original scoped operation intent and qualified evidence; accepted delivery, durable source mutation, reader observation and downstream application are different.

# Scalability

No semantic limit is imposed on eligible mention notification work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ActionDenied`, `UnqualifiedSource`, `ReceiptMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `NoticeRef`, `SourceOwner`, `Scope`, `ActionKind`, `DecisionRef`, `ReceiptKind`, `SubjectRev`, `NoticeStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Text mentions two same-name labels but only one actual mention recipient ID is supplied. Projection shows one recipient with no inferred second.

Shared acceptance context: Apply [Q](../../NOTIFICATIONS-ACCEPTANCE-156.md#q) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
