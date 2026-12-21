# Ownership

This file owns the organisations module surface contract for Admin `organisations`. The planned target `src/organisations/mod.rs` appears in the [pinned master](../../ADMIN-DESIGN.md) at source line 791.

Exact planned placement: [pinned master](../../ADMIN-DESIGN.md) at source line 791; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own identity, Book grants, security or ledger policy, deployment execution, data plane records, regulated transactions or arbitrary remote execution.

# Invariants

Requests, review and applicable authority are separate. Admin does not own grants, identity or external command execution; audit records authenticated actor independently from requester labels. Expose only the mapped local interfaces: `organisation_admin_context.rs`, `organisation_admin_projection.rs`, `organisation_capability_projection.rs`, `organisation_change_request.rs`, `organisation_configuration.rs`, `organisation_feature_configuration.rs`, `organisation_maintenance_request.rs`, `organisation_reference.rs`, `organisation_resource_request.rs`, `organisation_status_binding.rs`, `tenancy_binding.rs`. Importing creates no permission, network action or configuration mutation.

Reconciliation rule: Organisation administration facade retains exact tenant and organisation reference, declared capability descriptions and proposed configuration separately from owner state or record permission. Direct child contracts: `organisation_admin_context.rs`, `organisation_admin_projection.rs`, `organisation_capability_projection.rs`, `organisation_change_request.rs`, `organisation_configuration.rs`, `organisation_feature_configuration.rs`, `organisation_maintenance_request.rs`, `organisation_reference.rs`, `organisation_resource_request.rs`, `organisation_status_binding.rs`, `tenancy_binding.rs`.

# Integration

```text
verified actor and scoped administrative intent
   ↓
organisations module surface
   ↓
authority owner and request review
```

Preserve original scoped source and exact evidence; registered, authorized, admitted, delivered, applied and independently confirmed are distinct.

# Scalability

No semantic limit is imposed on eligible organisations module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ApprovalMissing`, `ActorUnverified`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `request_id`, `scope_ref`, `actor_ref`, `approval_revision`, `operation_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Mock O1 configuration C2 proposed, recorded C1 current and financial read denied. Display allowed labels and proposal metadata only, no financial data.

Apply [A01](../../ADMIN-ACCEPTANCE-174.md#a01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
