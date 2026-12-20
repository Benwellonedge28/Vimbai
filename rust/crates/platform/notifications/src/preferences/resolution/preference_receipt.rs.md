<!-- Preferences / preference receipt; planned design only, no implementation claimed. -->

# Ownership

This file owns the preference receipt contract for Notifications `preferences/resolution`. The planned target `src/preferences/resolution/preference_receipt.rs` appears in the [pinned master](../../../NOTIFICATIONS-DESIGN.md) at source line 1508.

# Does not own

This file does not own domain action, publication approval, financial processing or authorization grants. Only qualified sender/provider evidence can support an external delivery outcome. No protected effect is executed here.

# Invariants

Resolve consent, scope, entitlement and channel preferences independently; apply lawful operator-configured rules without inventing permission. Quiet-hour periods and future resumption bind zone and explicit clock policy. Do not send to a fallback channel without approval. Keep preference receipt pinned to authorized edition, recipient scope and original operation. Record ordered attempts without deriving accepted delivery from addressing, dispatch or a generic receipt. This record only describes qualified local inbox or preference history. It does not send, queue, route or resume any message.

# Integration

~~~text
approved preferences and qualified communication policy
   ↓
Preferences / preference receipt
   ↓
authorized presentation and delivery decision
~~~

# Scalability

No semantic limit is imposed on eligible preference receipt work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ConsentMissing`, `PolicyAmbiguous`, `Deferred`, `ChannelDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `RecipientRef`, `Scope`, `PolicyEdition`, `PreferenceEdition`, `ChannelRef`, `Zone`, `ScheduleCutoff`, `Decision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/preferences/resolution/preference_receipt.rs, use an isolated fixture for this contract: Keep preference receipt pinned to authorized edition, recipient scope and original operation. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.
