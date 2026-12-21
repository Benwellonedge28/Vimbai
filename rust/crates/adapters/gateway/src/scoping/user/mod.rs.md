# Ownership

This file owns the scoping / user module surface contract for Gateway `scoping/user`. The planned target `src/scoping/user/mod.rs` appears in the [pinned master](../../../RUST-GATEWAY-DESIGN.md) at source line 1127.

Exact planned placement: [pinned master](../../../RUST-GATEWAY-DESIGN.md) at source line 1127; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own identity, membership and role grants, deployment, Wire types, accounting, ledger commits or arbitrary remote execution.

# Invariants

Authentication, visibility, commercial entitlement and current authorization are separate checks. Public access is explicit and narrowly declared. Use established security interfaces and owner decisions only. Expose only the mapped local interfaces: `user_scope.rs`, `user_scope_binding.rs`. Importing creates no permission, network action or configuration mutation.

Reconciliation rule: User-scope namespace catalogues typed scope and owner binding references, without converting a displayed reference into permission. Direct child contracts: `user_scope.rs`, `user_scope_binding.rs`.

# Integration

```text
independent authentication, access decisions and scoped policy
   ↓
scoping / user module surface
   ↓
authorized request admission
```

Preserve original scoped source and exact evidence; registered, authorized, admitted, delivered, applied and independently confirmed are distinct.

# Scalability

No semantic limit is imposed on eligible scoping / user module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthenticationRequired`, `ScopeDenied`, `ApprovalPending`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `principal_ref`, `book_id`, `authority_revision`, `decision_ref`, `access_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Fixture user-scope reference U and owner reference B exist but no permission observation; inventory labels both references and permission unverified.

Apply [G02](../../../GATEWAY-ACCEPTANCE-174.md#g02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
