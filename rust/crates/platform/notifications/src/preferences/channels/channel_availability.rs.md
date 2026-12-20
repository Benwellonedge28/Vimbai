<!-- Preferences / channel availability; planned design only, no implementation claimed. -->

# Ownership

This file owns the scoped channel availability administrative record or status rule. Keep channel availability pinned to authorized edition, recipient scope and original operation.

# Does not own

This file does not own domain action, publication approval, financial processing or authorization grants. Only qualified sender/provider evidence can support an external delivery outcome. Reading or changing local metadata is not permission to send, deliver, publish, or contact a provider.

# Invariants

Resolve consent, scope, entitlement and channel preferences independently; apply lawful operator-configured rules without inventing permission. Quiet-hour periods and future resumption bind zone and explicit clock policy. Do not send to a fallback channel without approval. Keep channel availability pinned to authorized edition, recipient scope and original operation. Record ordered attempts without deriving accepted delivery from addressing, dispatch or a generic receipt. This boundary outputs only a local administrative record, status or inert evidence reference. Retain rejection and stale decision as explicit states; no record is authority to run another operation.

# Integration

~~~text
approved preferences and qualified communication policy
   ↓
Preferences / channel availability
   ↓
Authorized internal review or read-only status consumer; source context: authorized presentation and delivery decision
~~~

# Scalability

No semantic limit is imposed on eligible channel availability work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ConsentMissing`, `PolicyAmbiguous`, `Deferred`, `ChannelDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `RecipientRef`, `Scope`, `PolicyEdition`, `PreferenceEdition`, `ChannelRef`, `Zone`, `ScheduleCutoff`, `Decision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Use inert fixtures to exercise this named rule: Keep channel availability pinned to authorized edition, recipient scope and original operation. Assert the allowed administrative output and a violating alternative without communications, posting or any external action.
