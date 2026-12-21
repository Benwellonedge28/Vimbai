# Ownership

This file owns the administrative scopes / user module surface contract for Admin `administrative_scopes/user`. The planned target `src/administrative_scopes/user/mod.rs` appears in the [pinned master](../../../ADMIN-DESIGN.md) at source line 658.

Exact planned placement: [pinned master](../../../ADMIN-DESIGN.md) at source line 658; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own identity, Book grants, security or ledger policy, deployment execution, data plane records, regulated transactions or arbitrary remote execution.

# Invariants

Requests, review and applicable authority are separate. Admin does not own grants, identity or external command execution; audit records authenticated actor independently from requester labels. Expose only the mapped local interfaces: `principal_binding.rs`, `user_scope.rs`. Importing creates no permission, network action or configuration mutation.

Reconciliation rule: User scope metadata retains exact represented principal reference and owner-qualified record scope rather than deriving permission from role title. Direct child contracts: `principal_binding.rs`, `user_scope.rs`.

# Integration

```text
verified actor and scoped administrative intent
   ↓
administrative scopes / user module surface
   ↓
authority owner and request review
```

Preserve original scoped source and exact evidence; registered, authorized, admitted, delivered, applied and independently confirmed are distinct.

# Scalability

No semantic limit is imposed on eligible administrative scopes / user module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ApprovalMissing`, `ActorUnverified`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `request_id`, `scope_ref`, `actor_ref`, `approval_revision`, `operation_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Mock user U1 labelled Admin has owner read deny for B1. Return administrative scope metadata and no B1 details.

Apply [A01](../../../ADMIN-ACCEPTANCE-174.md#a01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
