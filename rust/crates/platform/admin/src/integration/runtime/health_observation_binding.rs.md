<!-- Health Observation Binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the health observation binding contract for Admin `integration/runtime`. The pinned owner design declares `src/integration/runtime/health_observation_binding.rs` at line 2468.

# Does not own

This file does not own identity, Book grants, security or ledger policy, deployment execution, data plane records, regulated transactions or arbitrary remote execution.

# Invariants

Record factual actor separately from requested-for label. An audit message or request receipt does not prove a deployment, grant or protected operation. No arbitrary payload execution. For health observation binding, resolve an approved registered route, contract version and authorized owner only. Do not expand destination scope or treat a transport response as independently applied.

# Integration

~~~text
authenticated actor and immutable result with authorized projection
   ↓
Health Observation Binding
   ↓
scoped audit, event bus and review
~~~

# Scalability

No semantic limit is imposed on eligible health observation binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ActorMismatch`, `AuditEvidenceMissing`, `DeliveryUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `actor_ref`, `requester_ref`, `original_operation_id`, `receipt_ref`, `redaction_scope`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An administrative request names a colleague as requester. Audit remembers the verified actor and separately the requested-for subject without claiming the colleague approved it. At the health observation binding boundary, verify that for health observation binding, resolve an approved registered route, contract version and authorized owner only. Record unfinished coverage separately.
