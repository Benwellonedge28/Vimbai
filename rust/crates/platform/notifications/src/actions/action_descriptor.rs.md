<!-- Action Descriptor; planned design only, no implementation claimed. -->

# Ownership

This file owns the action descriptor contract for Notifications `actions`. The planned target `src/actions/action_descriptor.rs` is declared in its pinned owner design, line 1735.

# Does not own

This file does not own domain action, publication approval, financial processing or authorization grants. Only qualified sender/provider evidence can support an external delivery outcome.

# Invariants

A notice, user action descriptor and navigation link grant no approval, posting, payments or execution. Action revalidates session, target scope and audience. An inferred priority, reminder or intelligence signal cannot authorize autonomous change. Carry action descriptor with the exact qualified actions record. Do not infer another scope, source revision or owner outcome.

# Integration

~~~text
qualified source-domain notice evidence
   ↓
Action Descriptor
   ↓
inert navigation and independently authorized downstream controllers
~~~

# Scalability

No semantic limit is imposed on eligible action descriptor work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ActionDenied`, `UnqualifiedSource`, `ReceiptMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `NoticeRef`, `SourceOwner`, `Scope`, `ActionKind`, `DecisionRef`, `ReceiptKind`, `SubjectRev`, `NoticeStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An approval banner names a pending request. Selecting it only opens an authorized detail view; permission revoked in the meantime prevents state access or transition. No real process or message launched. In the action descriptor projection, verify the scoped outcome specified in Invariants without assigning a new authoritative state.
