# Ownership

This file owns the channel entitlement contract for Notifications `entitlement_binding`. The planned target `src/entitlement_binding/channel_entitlement.rs` appears in the [pinned master](../../NOTIFICATIONS-DESIGN.md) at source line 2893.

# Does not own

This file does not own domain action, publication approval, financial processing or authorization grants. Only qualified sender/provider evidence can support an external delivery outcome.

# Invariants

Resolve consent, scope, entitlement and channel preferences independently; apply lawful operator-configured rules without inventing permission. Quiet-hour periods and future resumption bind zone and explicit clock policy. Do not send to a fallback channel without approval. Keep channel entitlement pinned to authorized edition, recipient scope and original operation. Record ordered attempts without deriving accepted delivery from addressing, dispatch or a generic receipt.

Store channel-specific entitlement evidence, independently of provider or user outcome.

# Integration

```text
approved preferences and qualified communication policy
   ↓
channel entitlement
   ↓
authorized presentation and delivery decision
```

Preserve original scoped operation intent and qualified evidence; accepted delivery, durable source mutation, reader observation and downstream application are different.

# Scalability

No semantic limit is imposed on eligible channel entitlement work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ConsentMissing`, `PolicyAmbiguous`, `Deferred`, `ChannelDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `RecipientRef`, `Scope`, `PolicyEdition`, `PreferenceEdition`, `ChannelRef`, `Zone`, `ScheduleCutoff`, `Decision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A fixture grants in-app entitlement only; email remains unqualified and no delivery outcome is created.

Apply [N](../../NOTIFICATIONS-ACCEPTANCE-156.md#n) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
