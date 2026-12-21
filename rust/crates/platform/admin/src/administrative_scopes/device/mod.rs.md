# Ownership

This file owns the administrative scopes / device module surface contract for Admin `administrative_scopes/device`. The planned target `src/administrative_scopes/device/mod.rs` appears in the [pinned master](../../../ADMIN-DESIGN.md) at source line 663.

Exact planned placement: [pinned master](../../../ADMIN-DESIGN.md) at source line 663; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own identity, Book grants, security or ledger policy, deployment execution, data plane records, regulated transactions or arbitrary remote execution.

# Invariants

Requests, review and applicable authority are separate. Admin does not own grants, identity or external command execution; audit records authenticated actor independently from requester labels. Expose only the mapped local interfaces: `device_binding.rs`, `device_scope.rs`. Importing creates no permission, network action or configuration mutation.

Reconciliation rule: Device scope metadata facade retains opaque device reference and declared administrative scope independently from permission to read any device-related record. Direct child contracts: `device_binding.rs`, `device_scope.rs`.

# Integration

```text
verified actor and scoped administrative intent
   ↓
administrative scopes / device module surface
   ↓
authority owner and request review
```

Preserve original scoped source and exact evidence; registered, authorized, admitted, delivered, applied and independently confirmed are distinct.

# Scalability

No semantic limit is imposed on eligible administrative scopes / device module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ApprovalMissing`, `ActorUnverified`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `request_id`, `scope_ref`, `actor_ref`, `approval_revision`, `operation_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Mock D1 belongs T1, request T2. Report scope mismatch in synthetic validation, no T2 device details or permission.

Apply [A01](../../../ADMIN-ACCEPTANCE-174.md#a01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
