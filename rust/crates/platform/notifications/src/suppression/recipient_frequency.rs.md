<!-- Notifications recipient frequency; planned design only, no implementation claimed. -->

# Ownership

This file owns the recipient frequency contract for Notifications `suppression`. The planned target `src/suppression/recipient_frequency.rs` appears in the pinned master at source line 1716.

# Does not own

This file does not own domain action, publication approval, financial processing or authorization grants. Only qualified sender/provider evidence can support an external delivery outcome; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Resolve consent, scope, entitlement and channel preferences independently; apply lawful operator-configured rules without inventing permission. Quiet-hour periods and future resumption bind zone and explicit clock policy. Do not send to a fallback channel without approval. Keep recipient frequency pinned to authorized edition, recipient scope and original operation. Record ordered attempts without deriving accepted delivery from addressing, dispatch or a generic receipt.

# Integration

~~~text
approved preferences and qualified communication policy
   ↓
Notifications recipient frequency
   ↓
authorized presentation and delivery decision
~~~

# Scalability

No semantic limit is imposed on eligible recipient frequency work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ConsentMissing`, `PolicyAmbiguous`, `Deferred`, `ChannelDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `RecipientRef`, `Scope`, `PolicyEdition`, `PreferenceEdition`, `ChannelRef`, `Zone`, `ScheduleCutoff`, `Decision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A notice spans a local clock change and is deferred under configured quiet hours. On resume recheck eligibility; a disabled email channel cannot be silently substituted. Separately verify this recipient frequency read model reports unavailable rather than making an unqualified owner result appear complete.
