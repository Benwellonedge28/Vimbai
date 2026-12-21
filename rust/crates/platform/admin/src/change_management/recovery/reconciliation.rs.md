<!-- Change management / reconciliation; planned design only, no implementation claimed. -->

# Ownership

This file owns the reconciliation contract for Admin `change_management/recovery`. The planned target `src/change_management/recovery/reconciliation.rs` appears in the [pinned master](../../../ADMIN-DESIGN.md) at source line 1845.

# Does not own

This file does not own identity, Book grants, security or ledger policy, deployment execution, data plane records, regulated transactions or arbitrary remote execution. No protected effect is executed here.

# Invariants

Scheduled, approved, rollout attempted and independently confirmed are different. No arbitrary software execution; Admin coordinates named authorized lifecycle operations only. For reconciliation, bind the change management / recovery interface to an approved scope and edition. Neither configuration nor availability alone establishes authority or an applied effect. This record is administrative status only. No deployment, restart, maintenance execution, feature enablement, or authority change follows from it.

# Integration

~~~text
approved rollout graph and immutable release evidence
   ↓
Change management / reconciliation
   ↓
registered deployment owner and independent outcome review
~~~

# Scalability

No semantic limit is imposed on eligible reconciliation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ReleaseUnqualified`, `DeploymentUnverified`, `RevisionChanged`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `release_id`, `artifact_ref`, `rollout_scope`, `activation_status`, `deployment_receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/change_management/recovery/reconciliation.rs, use an isolated fixture for this contract: For reconciliation, bind the change management / recovery interface to an approved scope and edition. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.
