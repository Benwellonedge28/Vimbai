<!-- Src Preferences Resolution module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named resolution module interfaces, including `effective_preferences.rs`, `preference_conflict.rs`, `preference_inheritance.rs`, `preference_override.rs`, `preference_receipt.rs`. The pinned owner design declares `src/preferences/resolution/mod.rs` at line 1503.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Resolve consent, scope, entitlement and channel preferences independently; apply lawful operator-configured rules without inventing permission. Quiet-hour periods and future resumption bind zone and explicit clock policy. Do not send to a fallback channel without approval. Expose only declared child interfaces: `effective_preferences.rs`, `preference_conflict.rs`, `preference_inheritance.rs`, `preference_override.rs`, `preference_receipt.rs`. Import does not render, publish, transmit or grant access. Expose each previously verified child interface only in its declared role: `effective_preferences.rs`, `preference_conflict.rs`, `preference_inheritance.rs`, `preference_override.rs`, `preference_receipt.rs`. Importing the group dispatches no work.

# Integration

~~~text
approved preferences and qualified communication policy
   ↓
Src Preferences Resolution module boundary
   ↓
authorized presentation and delivery decision
~~~

# Scalability

No semantic limit is imposed on eligible preferences / resolution module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ConsentMissing`, `PolicyAmbiguous`, `Deferred`, `ChannelDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `RecipientRef`, `Scope`, `PolicyEdition`, `PreferenceEdition`, `ChannelRef`, `Zone`, `ScheduleCutoff`, `Decision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A notice spans a local clock change and is deferred under configured quiet hours. On resume recheck eligibility; a disabled email channel cannot be silently substituted. In a synthetic composition fixture, import each previously qualified child (`effective_preferences.rs`, `preference_conflict.rs`, `preference_inheritance.rs`, `preference_override.rs`, `preference_receipt.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
