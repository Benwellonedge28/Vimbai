# Ownership

This file owns the readiness binding contract for Admin `rollout/verification`. The planned target `src/rollout/verification/readiness_binding.rs` appears in the [pinned master](../../../ADMIN-DESIGN.md) at source line 1427.

Exact planned placement: [pinned master](../../../ADMIN-DESIGN.md) at source line 1427; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own identity, Book grants, security or ledger policy, deployment execution, data plane records, regulated transactions or arbitrary remote execution.

# Invariants

Scheduled, approved, rollout attempted and independently confirmed are different. No arbitrary software execution; Admin coordinates named authorized lifecycle operations only. For readiness binding, resolve an approved registered route, contract version and authorized owner only. Do not expand destination scope or treat a transport response as independently applied.

Reconciliation rule: Readiness reference metadata separates descriptor readiness observation and its source revision from currently proposed plan edition.

# Integration

```text
approved rollout graph and immutable release evidence
   ↓
readiness binding
   ↓
registered deployment owner and independent outcome review
```

Preserve original scoped source and exact evidence; registered, authorized, admitted, delivered, applied and independently confirmed are distinct.

# Scalability

No semantic limit is imposed on eligible readiness binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ReleaseUnqualified`, `DeploymentUnverified`, `RevisionChanged`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `release_id`, `artifact_ref`, `rollout_scope`, `activation_status`, `deployment_receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Mock profile ready under plan R1 while request concerns R2. Return R1 historical readiness and R2 unqualified, no rollout action.

Apply [A03](../../../ADMIN-ACCEPTANCE-174.md#a03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
