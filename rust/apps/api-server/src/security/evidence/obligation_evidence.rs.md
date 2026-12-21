# Ownership

This file owns the obligation evidence contract for Api Server `security/evidence`. The planned target `src/security/evidence/obligation_evidence.rs` appears in the [pinned master](../../../API-SERVER-DESIGN.md) at source line 980.

Exact owning design pin: [rust/apps/api-server/API-SERVER-DESIGN.md:980](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/apps/api-server/API-SERVER-DESIGN.md#L980).

# Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only.

# Invariants

Resolve identity, scoped authority, approval and entitlement separately. Denied or stale authority cannot grant access or expose data; only owner-supported decisions enter qualified operations. For obligation evidence, validate the applicable security / evidence interface against its edition and scope. Separate requests, qualified outcomes and unknown response states.

**File-specific invariant:** An obligation evidence descriptor preserves required obligation reference and owner-supplied satisfaction status independently of decision result. Unknown mandatory obligation prevents qualified effect.

# Integration

```text
verified caller context and owning policy decisions
   ↓
obligation evidence
   ↓
scoped handler admission and protected projections
```

Preserve original scoped source and exact evidence; received, staged, admitted, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible obligation evidence work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthorizationDenied`, `ApprovalPending`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `principal_ref`, `book_id`, `authority_revision`, `approval_ref`, `policy_edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [A02](../../../API-SERVER-ACCEPTANCE-175.md#a02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Toy request owner decision Permit, required obligation grade Unknown, expected nonqualified invocation without evaluating real obligation.

Original acceptance trace: `rust/apps/api-server/API-SERVER-ACCEPTANCE-175.md#a02`. This is design qualification only; execution and owner acceptance remain NotRun.
