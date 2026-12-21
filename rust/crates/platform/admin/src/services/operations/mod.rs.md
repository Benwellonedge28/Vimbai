# Ownership

This file owns the services / operations module surface contract for Admin `services/operations`. The planned target `src/services/operations/mod.rs` appears in the [pinned master](../../../ADMIN-DESIGN.md) at source line 1538.

Exact planned location: [pinned master](../../../ADMIN-DESIGN.md) line 1538; design only, not implementation or execution evidence.

# Does not own

This file does not own identity, Book grants, security or ledger policy, deployment execution, data plane records, regulated transactions or arbitrary remote execution.

# Invariants

Catalogue samples and timestamped display rows do not establish live readiness. Quotas are operational, not limits on legitimate accounting data or ownership. Expose only the mapped local interfaces: `activation_request.rs`, `operation_result.rs`, `restart_request.rs`, `restriction_request.rs`, `shutdown_request.rs`. Importing creates no permission, network action or configuration mutation.

Reconciliation rule: Historical service request and supplied result descriptors remain distinct from independently verified observed service lifecycle state. Exact direct child contracts: `activation_request.rs`, `operation_result.rs`, `restart_request.rs`, `restriction_request.rs`, `shutdown_request.rs`.

# Integration

```text
scoped operational readings and configured allocation policy
   ↓
services / operations module surface
   ↓
operator projection and maintenance review
```

Preserve original scoped source and exact evidence; registered, authorized, admitted, delivered, applied and independently confirmed are distinct.

# Scalability

No semantic limit is imposed on eligible services / operations module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `HealthUnknown`, `PolicyMissing`, `BudgetExceeded`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `service_ref`, `health_basis`, `evidence_time`, `budget_edition`, `status_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A service restart request R1 has no result; report request record and outcome unknown, not restarted.

Apply [A04](../../../ADMIN-ACCEPTANCE-174.md#a04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
