# Ownership

This file owns the recovery signal contract for Notifications `security_binding`. The planned target `src/security_binding/recovery_signal.rs` appears in the [pinned master](../../NOTIFICATIONS-DESIGN.md) at source line 2046.

Exact owning design pin: [rust/crates/platform/notifications/NOTIFICATIONS-DESIGN.md:2046](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/notifications/NOTIFICATIONS-DESIGN.md#L2046).

# Does not own

This file does not own domain action, publication approval, financial processing or authorization grants. Only qualified sender/provider evidence can support an external delivery outcome.

# Invariants

A notice, user action descriptor and navigation link grant no approval, posting, payments or execution. Action revalidates session, target scope and audience. An inferred priority, reminder or intelligence signal cannot authorize autonomous change. For recovery signal, inspect original identity and durable owner record before acting; uncertain status must not create another send or change issued history.

**File-specific invariant:** Recovery signal refers only to independent recorded recovery-owner outcome and original operation identity. A pending request cannot become completed recovery or credential/session change.

# Integration

```text
qualified source-domain notice evidence
   ↓
recovery signal
   ↓
inert navigation and independently authorized downstream controllers
```

Preserve original scoped operation intent and qualified evidence; accepted delivery, durable source mutation, reader observation and downstream application are different.

# Scalability

No semantic limit is imposed on eligible recovery signal work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ActionDenied`, `UnqualifiedSource`, `ReceiptMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `NoticeRef`, `SourceOwner`, `Scope`, `ActionKind`, `DecisionRef`, `ReceiptKind`, `SubjectRev`, `NoticeStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [Q](../../NOTIFICATIONS-ACCEPTANCE-156.md#q) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Mock recovery operation R has pending report and no owner completion. Notice descriptor records pending, no recovery or delivery action.

Original acceptance trace: `rust/crates/platform/notifications/NOTIFICATIONS-ACCEPTANCE-156.md#q`. This is design qualification only; execution and owner acceptance remain NotRun.
