# Ownership

This file owns the admission receipt contract for Gateway `admission`. The planned target `src/admission/admission_receipt.rs` appears in the [pinned master](../../RUST-GATEWAY-DESIGN.md) at source line 921.

Exact planned placement: [pinned master](../../RUST-GATEWAY-DESIGN.md) at source line 921; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own identity, membership and role grants, deployment, Wire types, accounting, ledger commits or arbitrary remote execution.

# Invariants

Authentication, visibility, commercial entitlement and current authorization are separate checks. Public access is explicit and narrowly declared. Use established security interfaces and owner decisions only. For admission receipt, carry exact source, verified attribution and observed status. Apply current disclosure rules and separate transport, application and completion.

Reconciliation rule: Historical admission receipt records admission outcome, original request reference and scope independently of application result; absence of the latter cannot be interpreted as completed operation.

# Integration

```text
independent authentication, access decisions and scoped policy
   ↓
admission receipt
   ↓
authorized request admission
```

Preserve original scoped source and exact evidence; registered, authorized, admitted, delivered, applied and independently confirmed are distinct.

# Scalability

No semantic limit is imposed on eligible admission receipt work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthenticationRequired`, `ScopeDenied`, `ApprovalPending`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `principal_ref`, `book_id`, `authority_revision`, `decision_ref`, `access_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Synthetic receipt A lists admitted request Q with no application observation; audit summary records admission and operation outcome unknown.

Apply [G02](../../GATEWAY-ACCEPTANCE-174.md#g02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
