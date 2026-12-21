<!-- Financial / accounting evidence binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the accounting evidence binding contract for Notifications `financial/accounting`. The planned target `src/financial/accounting/accounting_evidence_binding.rs` appears in the [pinned master](../../../NOTIFICATIONS-DESIGN.md) at source line 1990.

# Does not own

This file does not own domain action, publication approval, financial processing or authorization grants. Only qualified sender/provider evidence can support an external delivery outcome. No protected effect is executed here.

# Invariants

A notice, user action descriptor and navigation link grant no approval, posting, payments or execution. Action revalidates session, target scope and audience. An inferred priority, reminder or intelligence signal cannot authorize autonomous change. Validate accounting evidence binding against named owner and approved requirements; integrity, scope, authenticity and completeness are separate results. A local history or preference record is not authorization to queue, route, send, receive, or resume any message.

# Integration

~~~text
qualified source-domain notice evidence
   ↓
Financial / accounting evidence binding
   ↓
inert navigation and independently authorized downstream controllers
~~~

# Scalability

No semantic limit is imposed on eligible accounting evidence binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ActionDenied`, `UnqualifiedSource`, `ReceiptMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `NoticeRef`, `SourceOwner`, `Scope`, `ActionKind`, `DecisionRef`, `ReceiptKind`, `SubjectRev`, `NoticeStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/financial/accounting/accounting_evidence_binding.rs, use an isolated fixture for this contract: Validate accounting evidence binding against named owner and approved requirements; integrity, scope, authenticity and completeness are separate results. Keep count and display label equal, swap the single owner ID or edition governed here, and require an explicit incompatibility without coalescing old records.
