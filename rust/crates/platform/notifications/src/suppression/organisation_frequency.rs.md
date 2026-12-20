<!-- Organisation Frequency evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the organisation frequency contract for Notifications `suppression`. The pinned owner design declares `src/suppression/organisation_frequency.rs` at line 1719.

# Does not own

This file does not own domain action, publication approval, financial processing or authorization grants. Only qualified sender/provider evidence can support an external delivery outcome.

# Invariants

Resolve consent, scope, entitlement and channel preferences independently; apply lawful operator-configured rules without inventing permission. Quiet-hour periods and future resumption bind zone and explicit clock policy. Do not send to a fallback channel without approval. Carry organisation frequency with the exact qualified suppression record. Do not infer another scope, source revision or owner outcome.

# Integration

~~~text
approved preferences and qualified communication policy
   ↓
Organisation Frequency evidence boundary
   ↓
authorized presentation and delivery decision
~~~

# Scalability

No semantic limit is imposed on eligible organisation frequency work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ConsentMissing`, `PolicyAmbiguous`, `Deferred`, `ChannelDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `RecipientRef`, `Scope`, `PolicyEdition`, `PreferenceEdition`, `ChannelRef`, `Zone`, `ScheduleCutoff`, `Decision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A notice spans a local clock change and is deferred under configured quiet hours. On resume recheck eligibility; a disabled email channel cannot be silently substituted. Proposed file-specific synthetic fixture: Organizations A and B stage two under independent caps; third in A defers without changing B quota.
