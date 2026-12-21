# Ownership

This file owns the compliance binding module surface contract for Notifications `compliance_binding`. The planned target `src/compliance_binding/mod.rs` appears in the [pinned master](../../NOTIFICATIONS-DESIGN.md) at source line 2744.

# Does not own

This file does not own domain action, publication approval, financial processing or authorization grants. Only qualified sender/provider evidence can support an external delivery outcome.

# Invariants

Resolve consent, scope, entitlement and channel preferences independently; apply lawful operator-configured rules without inventing permission. Quiet-hour periods and future resumption bind zone and explicit clock policy. Do not send to a fallback channel without approval. Expose only declared child interfaces: `communication_policy_binding.rs`, `communication_restriction_binding.rs`, `compliance_evidence.rs`, `consent_requirement_binding.rs`, `data_residency_binding.rs`, `jurisdiction_binding.rs`, `mandatory_notice_binding.rs`, `retention_requirement_binding.rs`, `unsubscribe_requirement_binding.rs`. Import does not render, publish, transmit or grant access.

Preserve supplied compliance record state and reference edition without deciding compliance from notification wording.

# Integration

```text
approved preferences and qualified communication policy
   ↓
compliance binding module surface
   ↓
authorized presentation and delivery decision
```

Preserve original scoped operation intent and qualified evidence; accepted delivery, durable source mutation, reader observation and downstream application are different.

# Scalability

No semantic limit is imposed on eligible compliance binding module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ConsentMissing`, `PolicyAmbiguous`, `Deferred`, `ChannelDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `RecipientRef`, `Scope`, `PolicyEdition`, `PreferenceEdition`, `ChannelRef`, `Zone`, `ScheduleCutoff`, `Decision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Compliance record C1 is awaiting review although a notice says review is due; view still shows awaiting review.

Apply [N](../../NOTIFICATIONS-ACCEPTANCE-156.md#n) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
