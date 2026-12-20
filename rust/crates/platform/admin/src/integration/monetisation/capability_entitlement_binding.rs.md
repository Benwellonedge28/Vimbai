<!-- Admin capability entitlement binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the capability entitlement binding contract for Admin `integration/monetisation`. The planned target `src/integration/monetisation/capability_entitlement_binding.rs` appears in the pinned master at source line 2454.

# Does not own

This file does not own identity, Book grants, security or ledger policy, deployment execution, data plane records, regulated transactions or arbitrary remote execution; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Record factual actor separately from requested-for label. An audit message or request receipt does not prove a deployment, grant or protected operation. No arbitrary payload execution. For capability entitlement binding, use current scoped owner evidence. Input-provided labels are not verified claims, and health, commercial access and technical visibility cannot create grants.

# Integration

~~~text
authenticated actor and immutable result with authorized projection
   ↓
Admin capability entitlement binding
   ↓
scoped audit, event bus and review
~~~

# Scalability

No semantic limit is imposed on eligible capability entitlement binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ActorMismatch`, `AuditEvidenceMissing`, `DeliveryUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `actor_ref`, `requester_ref`, `original_operation_id`, `receipt_ref`, `redaction_scope`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** An administrative request names a colleague as requester. Audit remembers the verified actor and separately the requested-for subject without claiming the colleague approved it. Separately verify this capability entitlement binding read model reports unavailable rather than making an unqualified owner result appear complete.
