# Ownership

This file owns the admission decision contract for Gateway `admission`. The planned target `src/admission/admission_decision.rs` appears in the [pinned master](../../RUST-GATEWAY-DESIGN.md) at source line 919.

Exact planned placement: [pinned master](../../RUST-GATEWAY-DESIGN.md) at source line 919; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own identity, membership and role grants, deployment, Wire types, accounting, ledger commits or arbitrary remote execution.

# Invariants

Authentication, visibility, commercial entitlement and current authorization are separate checks. Public access is explicit and narrowly declared. Use established security interfaces and owner decisions only. For admission decision, bind the admission interface to an approved scope and edition. Neither configuration nor availability alone establishes authority or an applied effect.

Reconciliation rule: Historical admission decision descriptor preserves outcome, owner reference and scope as observed; decision receipt is not evidence of completed application work.

# Integration

```text
independent authentication, access decisions and scoped policy
   ↓
admission decision
   ↓
authorized request admission
```

Preserve original scoped source and exact evidence; registered, authorized, admitted, delivered, applied and independently confirmed are distinct.

# Scalability

No semantic limit is imposed on eligible admission decision work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthenticationRequired`, `ScopeDenied`, `ApprovalPending`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `principal_ref`, `book_id`, `authority_revision`, `decision_ref`, `access_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Fixture decision D recorded for request Q with no application result; audit summary lists D and application outcome unknown.

Apply [G02](../../GATEWAY-ACCEPTANCE-174.md#g02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
