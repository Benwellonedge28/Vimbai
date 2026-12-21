# Ownership

This file owns the administrative scopes module surface contract for Admin `administrative_scopes`. The planned target `src/administrative_scopes/mod.rs` appears in the [pinned master](../../ADMIN-DESIGN.md) at source line 632.

Exact planned placement: [pinned master](../../ADMIN-DESIGN.md) at source line 632; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own identity, Book grants, security or ledger policy, deployment execution, data plane records, regulated transactions or arbitrary remote execution.

# Invariants

Requests, review and applicable authority are separate. Admin does not own grants, identity or external command execution; audit records authenticated actor independently from requester labels. Expose only the mapped local interfaces: `book/`, `deployment/`, `device/`, `organisation/`, `scope.rs`, `scope_context.rs`, `scope_reference.rs`, `scope_registry.rs`, `scope_relationship.rs`, `scope_resolution.rs`, `scope_type.rs`, `scope_validation.rs`, `user/`. Importing creates no permission, network action or configuration mutation.

Reconciliation rule: Administrative scope facade exposes exact Book, organisation, device and deployment descriptor references independently of current access decision and authority to change them. Direct child contracts: `scope.rs`, `scope_context.rs`, `scope_reference.rs`, `scope_registry.rs`, `scope_relationship.rs`, `scope_resolution.rs`, `scope_type.rs`, `scope_validation.rs`.

# Integration

```text
verified actor and scoped administrative intent
   ↓
administrative scopes module surface
   ↓
authority owner and request review
```

Preserve original scoped source and exact evidence; registered, authorized, admitted, delivered, applied and independently confirmed are distinct.

# Scalability

No semantic limit is imposed on eligible administrative scopes module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ApprovalMissing`, `ActorUnverified`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `request_id`, `scope_ref`, `actor_ref`, `approval_revision`, `operation_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Mock request B1 within O1 scope, owner read denied. Display allowed scope references only and no Book record details.

Apply [A01](../../ADMIN-ACCEPTANCE-174.md#a01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
