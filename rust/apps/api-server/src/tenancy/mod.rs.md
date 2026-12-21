# Ownership

This file owns the tenancy module surface contract for Api Server `tenancy`. The planned target `src/tenancy/mod.rs` appears in the [pinned master](../../API-SERVER-DESIGN.md) at source line 923.

Exact owning design pin: [rust/apps/api-server/API-SERVER-DESIGN.md:923](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/apps/api-server/API-SERVER-DESIGN.md#L923).

# Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only.

# Invariants

Resolve identity, scoped authority, approval and entitlement separately. Denied or stale authority cannot grant access or expose data; only owner-supported decisions enter qualified operations. Expose only mapped local interfaces: `access/`, `book_binding.rs`, `membership_binding.rs`, `organisation_binding.rs`, `scope_resolution.rs`, `scope_validation.rs`, `tenancy_context.rs`, `tenancy_gate.rs`, `verification/`. Imports perform no work and confer no authority.

**File-specific invariant:** Expose exactly tenancy_gate.rs, tenancy_context.rs, membership_binding.rs, organisation_binding.rs, book_binding.rs, scope_resolution.rs, scope_validation.rs, access/mod.rs, verification/mod.rs child descriptors; context, gate, access and verification descriptions preserve exact scope references and evidence grades separately; no catalogue determines access. Direct owner-local child contracts: `access/mod.rs.md`, `book_binding.rs.md`, `membership_binding.rs.md`, `organisation_binding.rs.md`, `scope_resolution.rs.md`, `scope_validation.rs.md`, `tenancy_context.rs.md`, `tenancy_gate.rs.md`, `verification/mod.rs.md`.

# Integration

```text
verified caller context and owning policy decisions
   ↓
tenancy module surface
   ↓
scoped handler admission and protected projections
```

Preserve original scoped source and exact evidence; received, staged, admitted, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible tenancy module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthorizationDenied`, `ApprovalPending`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `principal_ref`, `book_id`, `authority_revision`, `approval_ref`, `policy_edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [A02](../../API-SERVER-ACCEPTANCE-175.md#a02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Inspect toy tenancy catalogue with required context Unknown and gate NotRun, preserve entries and nonqualification without access checks.

Original acceptance trace: `rust/apps/api-server/API-SERVER-ACCEPTANCE-175.md#a02`. This is design qualification only; execution and owner acceptance remain NotRun.
