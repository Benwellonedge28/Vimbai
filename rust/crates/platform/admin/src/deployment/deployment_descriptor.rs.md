<!-- Deployment Descriptor; planned design only, no implementation claimed. -->

# Ownership

This file owns the deployment descriptor contract for Admin `deployment`. The pinned owner design declares `src/deployment/deployment_descriptor.rs` at line 723.

# Does not own

This file does not own identity, Book grants, security or ledger policy, deployment execution, data plane records, regulated transactions or arbitrary remote execution.

# Invariants

Scheduled, approved, rollout attempted and independently confirmed are different. No arbitrary software execution; Admin coordinates named authorized lifecycle operations only. For deployment descriptor, distinguish declared catalogue state and target profile from observed readiness or verified deployment. Missing evidence keeps status explicit and cannot change access.

# Integration

~~~text
approved rollout graph and immutable release evidence
   ↓
Deployment Descriptor
   ↓
registered deployment owner and independent outcome review
~~~

# Scalability

No semantic limit is imposed on eligible deployment descriptor work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ReleaseUnqualified`, `DeploymentUnverified`, `RevisionChanged`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `release_id`, `artifact_ref`, `rollout_scope`, `activation_status`, `deployment_receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An approved schedule reaches deadline but no deployment receipt exists. Keep scheduled or attempted as supported, not completed or service ready. At the deployment descriptor boundary, verify that for deployment descriptor, distinguish declared catalogue state and target profile from observed readiness or verified deployment. Record unfinished coverage separately.
