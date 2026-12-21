# Ownership

This file owns the entitlement binding module surface contract for Gateway `entitlement_binding`. The planned target `src/entitlement_binding/mod.rs` appears in the [pinned master](../../RUST-GATEWAY-DESIGN.md) at source line 1278.

Exact owning design pin: [rust/crates/adapters/gateway/RUST-GATEWAY-DESIGN.md:1278](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/adapters/gateway/RUST-GATEWAY-DESIGN.md#L1278).

# Does not own

This file does not own identity, membership and role grants, deployment, Wire types, accounting, ledger commits or arbitrary remote execution.

# Invariants

Authentication, visibility, commercial entitlement and current authorization are separate checks. Public access is explicit and narrowly declared. Use established security interfaces and owner decisions only. Expose only the mapped local interfaces: `book_entitlement_binding.rs`, `entitlement_context.rs`, `entitlement_decision_binding.rs`, `entitlement_freshness.rs`, `entitlement_requirement.rs`, `entitlement_verification.rs`. Importing creates no permission, network action or configuration mutation.

**File-specific invariant:** Expose entitlement_context, entitlement_requirement, book_entitlement_binding, entitlement_decision_binding, entitlement_freshness and entitlement_verification descriptors. Catalogue presence is not a subscription grant or Book authority. Direct owner-local child contracts: `book_entitlement_binding.rs.md`, `entitlement_context.rs.md`, `entitlement_decision_binding.rs.md`, `entitlement_freshness.rs.md`, `entitlement_requirement.rs.md`, `entitlement_verification.rs.md`.

# Integration

```text
independent authentication, access decisions and scoped policy
   ↓
entitlement binding module surface
   ↓
authorized request admission
```

Preserve original scoped source and exact evidence; registered, authorized, admitted, delivered, applied and independently confirmed are distinct.

# Scalability

No semantic limit is imposed on eligible entitlement binding module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Inspect six synthetic entries with supplied plan declaration Present and independent owner actual Book access Unknown; retain six entries and distinct statuses without accessing accounts or changing entitlements.

Original acceptance trace: `rust/crates/adapters/gateway/GATEWAY-ACCEPTANCE-174.md#g02`. This is design qualification only; execution and owner acceptance remain NotRun.
