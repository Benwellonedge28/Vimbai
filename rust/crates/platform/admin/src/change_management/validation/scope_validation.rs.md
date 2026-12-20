<!-- Admin scope validation; planned design only, no implementation claimed. -->

# Ownership

This file owns the scope validation contract for Admin `change_management/validation`. The planned target `src/change_management/validation/scope_validation.rs` appears in the pinned master at source line 1825.

# Does not own

This file does not own identity, Book grants, security or ledger policy, deployment execution, data plane records, regulated transactions or arbitrary remote execution; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Scheduled, approved, rollout attempted and independently confirmed are different. No arbitrary software execution; Admin coordinates named authorized lifecycle operations only. For scope validation, use current scoped owner evidence. Input-provided labels are not verified claims, and health, commercial access and technical visibility cannot create grants.

# Integration

~~~text
approved rollout graph and immutable release evidence
   ↓
Admin scope validation
   ↓
registered deployment owner and independent outcome review
~~~

# Scalability

No semantic limit is imposed on eligible scope validation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ReleaseUnqualified`, `DeploymentUnverified`, `RevisionChanged`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `release_id`, `artifact_ref`, `rollout_scope`, `activation_status`, `deployment_receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** An approved schedule reaches deadline but no deployment receipt exists. Keep scheduled or attempted as supported, not completed or service ready. Separately verify this scope validation read model reports unavailable rather than making an unqualified owner result appear complete.
