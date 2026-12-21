# Ownership

This file owns the authentication / mechanisms module surface contract for Api Server `authentication/mechanisms`. The planned target `src/authentication/mechanisms/mod.rs` appears in the [pinned master](../../../API-SERVER-DESIGN.md) at source line 857.

Exact owning design pin: [rust/apps/api-server/API-SERVER-DESIGN.md:857](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/apps/api-server/API-SERVER-DESIGN.md#L857).

# Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only.

# Invariants

Resolve identity, scoped authority, approval and entitlement separately. Denied or stale authority cannot grant access or expose data; only owner-supported decisions enter qualified operations. Expose only mapped local interfaces: `api_credential_binding.rs`, `bearer_token_binding.rs`, `device_identity_binding.rs`, `gateway_identity_binding.rs`, `service_identity_binding.rs`, `session_binding.rs`. Imports perform no work and confer no authority.

**File-specific invariant:** Expose exactly bearer_token_binding.rs, session_binding.rs, api_credential_binding.rs, device_identity_binding.rs, service_identity_binding.rs, gateway_identity_binding.rs child descriptors; mechanism descriptors preserve credential-reference metadata and independently supplied owner grades; catalogue never handles secret values or authenticates. Direct owner-local child contracts: `api_credential_binding.rs.md`, `bearer_token_binding.rs.md`, `device_identity_binding.rs.md`, `gateway_identity_binding.rs.md`, `service_identity_binding.rs.md`, `session_binding.rs.md`.

# Integration

```text
verified caller context and owning policy decisions
   ↓
authentication / mechanisms module surface
   ↓
scoped handler admission and protected projections
```

Preserve original scoped source and exact evidence; received, staged, admitted, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible authentication / mechanisms module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Inspect synthetic mechanism catalogue with device grade Unknown and session verification NotRun. Preserve all entries and no qualified context; no actual credentials.

Original acceptance trace: `rust/apps/api-server/API-SERVER-ACCEPTANCE-175.md#a02`. This is design qualification only; execution and owner acceptance remain NotRun.
