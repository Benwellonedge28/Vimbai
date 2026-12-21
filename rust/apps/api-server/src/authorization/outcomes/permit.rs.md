# Ownership

This file owns the permit contract for Api Server `authorization/outcomes`. The planned target `src/authorization/outcomes/permit.rs` appears in the [pinned master](../../../API-SERVER-DESIGN.md) at source line 908.

Exact planned placement: [pinned master](../../../API-SERVER-DESIGN.md) at source line 908; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only.

# Invariants

Resolve identity, scoped authority, approval and entitlement separately. Denied or stale authority cannot grant access or expose data; only owner-supported decisions enter qualified operations. For permit, validate the applicable authorization / outcomes interface against its edition and scope. Separate requests, qualified outcomes and unknown response states.

Reconciliation rule: An externally supplied permit observation is distinct from successful operation completion; the projection has no authority to invent an applied result.

# Integration

```text
verified caller context and owning policy decisions
   ↓
permit
   ↓
scoped handler admission and protected projections
```

Preserve original scoped source and exact evidence; received, staged, admitted, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible permit work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthorizationDenied`, `ApprovalPending`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `principal_ref`, `book_id`, `authority_revision`, `approval_ref`, `policy_edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Given fake decision permit plus persisted draft D with pending posting, assert the two status fields remain independent and receipt absent.

Apply [A02](../../../API-SERVER-ACCEPTANCE-175.md#a02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
