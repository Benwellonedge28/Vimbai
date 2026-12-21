# Ownership

This file owns the books module surface contract for Admin `books`. The planned target `src/books/mod.rs` appears in the [pinned master](../../ADMIN-DESIGN.md) at source line 815.

Exact planned placement: [pinned master](../../ADMIN-DESIGN.md) at source line 815; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own identity, Book grants, security or ledger policy, deployment execution, data plane records, regulated transactions or arbitrary remote execution.

# Invariants

Requests, review and applicable authority are separate. Admin does not own grants, identity or external command execution; audit records authenticated actor independently from requester labels. Expose only the mapped local interfaces: `book_admin_context.rs`, `book_admin_projection.rs`, `book_capability_projection.rs`, `book_change_request.rs`, `book_configuration_binding.rs`, `book_entitlement_binding.rs`, `book_feature_configuration.rs`, `book_lifecycle_binding.rs`, `book_maintenance_request.rs`, `book_reference.rs`, `book_resource_request.rs`, `book_security_binding.rs`. Importing creates no permission, network action or configuration mutation.

Reconciliation rule: Book administration facade combines exact Book reference, configuration descriptor and observed owner outcome without treating administrative capability as financial or Book record access. Direct child contracts: `book_admin_context.rs`, `book_admin_projection.rs`, `book_capability_projection.rs`, `book_change_request.rs`, `book_configuration_binding.rs`, `book_entitlement_binding.rs`, `book_feature_configuration.rs`, `book_lifecycle_binding.rs`, `book_maintenance_request.rs`, `book_reference.rs`, `book_resource_request.rs`, `book_security_binding.rs`.

# Integration

```text
verified actor and scoped administrative intent
   ↓
books module surface
   ↓
authority owner and request review
```

Preserve original scoped source and exact evidence; registered, authorized, admitted, delivered, applied and independently confirmed are distinct.

# Scalability

No semantic limit is imposed on eligible books module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ApprovalMissing`, `ActorUnverified`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `request_id`, `scope_ref`, `actor_ref`, `approval_revision`, `operation_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Mock B1 capability visible, configuration proposal C2 pending, current Book read denied. Return public capability and proposal metadata only, no Book records.

Apply [A01](../../ADMIN-ACCEPTANCE-174.md#a01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
