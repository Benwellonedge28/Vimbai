# Ownership

This file owns the security binding / revocation module surface contract for Gateway `security_binding/revocation`. The planned target `src/security_binding/revocation/mod.rs` appears in the [pinned master](../../../RUST-GATEWAY-DESIGN.md) at source line 1202.

Exact owning design pin: [rust/crates/adapters/gateway/RUST-GATEWAY-DESIGN.md:1202](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/adapters/gateway/RUST-GATEWAY-DESIGN.md#L1202).

# Does not own

This file does not own identity, membership and role grants, deployment, Wire types, accounting, ledger commits or arbitrary remote execution.

# Invariants

Authentication, visibility, commercial entitlement and current authorization are separate checks. Public access is explicit and narrowly declared. Use established security interfaces and owner decisions only. Expose only the mapped local interfaces: `active_connection_restriction.rs`, `authority_revision_binding.rs`, `revocation_evidence_binding.rs`, `stale_authority_detection.rs`. Importing creates no permission, network action or configuration mutation.

**File-specific invariant:** Expose exactly authority_revision_binding.rs, revocation_evidence_binding.rs, stale_authority_detection.rs, active_connection_restriction.rs child descriptors; revocation and stale evidence observations remain separately graded; absent current evidence cannot qualify ongoing access or disclosure. Direct owner-local child contracts: `active_connection_restriction.rs.md`, `authority_revision_binding.rs.md`, `revocation_evidence_binding.rs.md`, `stale_authority_detection.rs.md`.

# Integration

```text
independent authentication, access decisions and scoped policy
   ↓
security binding / revocation module surface
   ↓
authorized request admission
```

Preserve original scoped source and exact evidence; registered, authorized, admitted, delivered, applied and independently confirmed are distinct.

# Scalability

No semantic limit is imposed on eligible security binding / revocation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthenticationRequired`, `ScopeDenied`, `ApprovalPending`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `principal_ref`, `book_id`, `authority_revision`, `decision_ref`, `access_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [G02](../../../GATEWAY-ACCEPTANCE-174.md#g02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Inspect synthetic revocation catalogue where supplied authority grade Stale and active-connection restriction NotRun; preserve status distinctions and nonqualified continuation without contacting connections.

Original acceptance trace: `rust/crates/adapters/gateway/GATEWAY-ACCEPTANCE-174.md#g02`. This is design qualification only; execution and owner acceptance remain NotRun.
