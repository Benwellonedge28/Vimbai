# Ownership

This file owns the admission / outcomes module surface contract for Gateway `admission/outcomes`. The planned target `src/admission/outcomes/mod.rs` appears in the [pinned master](../../../RUST-GATEWAY-DESIGN.md) at source line 936.

Exact planned placement: [pinned master](../../../RUST-GATEWAY-DESIGN.md) at source line 936; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own identity, membership and role grants, deployment, Wire types, accounting, ledger commits or arbitrary remote execution.

# Invariants

Authentication, visibility, commercial entitlement and current authorization are separate checks. Public access is explicit and narrowly declared. Use established security interfaces and owner decisions only. Expose only the mapped local interfaces: `admitted.rs`, `approval_required.rs`, `challenge_required.rs`, `indeterminate.rs`, `refused.rs`, `unavailable.rs`. Importing creates no permission, network action or configuration mutation.

Reconciliation rule: Admission outcome catalogue exposes six distinct recorded outcome kinds and preserves which was actually observed; admission is not an application result. Direct child contracts: `admitted.rs`, `approval_required.rs`, `challenge_required.rs`, `indeterminate.rs`, `refused.rs`, `unavailable.rs`.

# Integration

```text
independent authentication, access decisions and scoped policy
   ↓
admission / outcomes module surface
   ↓
authorized request admission
```

Preserve original scoped source and exact evidence; registered, authorized, admitted, delivered, applied and independently confirmed are distinct.

# Scalability

No semantic limit is imposed on eligible admission / outcomes module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthenticationRequired`, `ScopeDenied`, `ApprovalPending`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `principal_ref`, `book_id`, `authority_revision`, `decision_ref`, `access_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Synthetic history includes admitted Q1 and approval-required Q2; catalogue labels those separately and reports zero confirmed application results.

Apply [G02](../../../GATEWAY-ACCEPTANCE-174.md#g02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
