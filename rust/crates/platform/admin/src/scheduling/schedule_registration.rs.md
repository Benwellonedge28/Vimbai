<!-- Schedule Registration; planned design only, no implementation claimed. -->

# Ownership

This file owns the schedule registration contract for Admin `scheduling`. The pinned owner design declares `src/scheduling/schedule_registration.rs` at line 1966.

# Does not own

This file does not own identity, Book grants, security or ledger policy, deployment execution, data plane records, regulated transactions or arbitrary remote execution.

# Invariants

Scheduled, approved, rollout attempted and independently confirmed are different. No arbitrary software execution; Admin coordinates named authorized lifecycle operations only. For schedule registration, pin exact intended scope, payload and effective edition. Separate draft, scope check, approval, applied state and ownership evidence.

# Integration

~~~text
approved rollout graph and immutable release evidence
   ↓
Schedule Registration
   ↓
registered deployment owner and independent outcome review
~~~

# Scalability

No semantic limit is imposed on eligible schedule registration work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ReleaseUnqualified`, `DeploymentUnverified`, `RevisionChanged`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `release_id`, `artifact_ref`, `rollout_scope`, `activation_status`, `deployment_receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An approved schedule reaches deadline but no deployment receipt exists. Keep scheduled or attempted as supported, not completed or service ready. At the schedule registration boundary, verify that for schedule registration, pin exact intended scope, payload and effective edition. Record unfinished coverage separately.
