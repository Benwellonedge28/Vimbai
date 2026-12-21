# Ownership

This file owns the access control binding module surface contract for Gateway `access_control_binding`. The planned target `src/access_control_binding/mod.rs` appears in the [pinned master](../../RUST-GATEWAY-DESIGN.md) at source line 1241.

Exact owning design pin: [rust/crates/adapters/gateway/RUST-GATEWAY-DESIGN.md:1241](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/adapters/gateway/RUST-GATEWAY-DESIGN.md#L1241).

# Does not own

This file does not own identity, membership and role grants, deployment, Wire types, accounting, ledger commits or arbitrary remote execution.

# Invariants

Authentication, visibility, commercial entitlement and current authorization are separate checks. Public access is explicit and narrowly declared. Use established security interfaces and owner decisions only. Expose only the mapped local interfaces: `access_control_verification.rs`, `authorisation_request_binding.rs`, `authorisation_result_binding.rs`, `operation_action_binding.rs`, `operation_resource_binding.rs`, `principal_attribute_binding.rs`, `resource_attribute_binding.rs`, `role_evidence_binding.rs`. Importing creates no permission, network action or configuration mutation.

**File-specific invariant:** Expose exactly operation_resource_binding.rs, operation_action_binding.rs, principal_attribute_binding.rs, resource_attribute_binding.rs, role_evidence_binding.rs, authorisation_request_binding.rs, authorisation_result_binding.rs, access_control_verification.rs child descriptors; request and result observations preserve exact scoped revisions and owner-result status independently from protected effect. Direct owner-local child contracts: `access_control_verification.rs.md`, `authorisation_request_binding.rs.md`, `authorisation_result_binding.rs.md`, `operation_action_binding.rs.md`, `operation_resource_binding.rs.md`, `principal_attribute_binding.rs.md`, `resource_attribute_binding.rs.md`, `role_evidence_binding.rs.md`.

# Integration

```text
independent authentication, access decisions and scoped policy
   ↓
access control binding module surface
   ↓
authorized request admission
```

Preserve original scoped source and exact evidence; registered, authorized, admitted, delivered, applied and independently confirmed are distinct.

# Scalability

No semantic limit is imposed on eligible access control binding module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthenticationRequired`, `ScopeDenied`, `ApprovalPending`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `principal_ref`, `book_id`, `authority_revision`, `decision_ref`, `access_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [G02](../../GATEWAY-ACCEPTANCE-174.md#g02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Inspect synthetic descriptor catalogue where required owner decision is Unknown and action NotRun; preserve both grades and unqualified result without checking permissions.

Original acceptance trace: `rust/crates/adapters/gateway/GATEWAY-ACCEPTANCE-174.md#g02`. This is design qualification only; execution and owner acceptance remain NotRun.
