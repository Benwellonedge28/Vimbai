# Ownership

This file owns the sensitive body handling contract for Gateway `privacy_binding`. The planned target `src/privacy_binding/sensitive_body_handling.rs` appears in the [pinned master](../../RUST-GATEWAY-DESIGN.md) at source line 1970.

Exact owning design pin: [rust/crates/adapters/gateway/RUST-GATEWAY-DESIGN.md:1970](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/adapters/gateway/RUST-GATEWAY-DESIGN.md#L1970).

# Does not own

This file does not own identity, membership and role grants, deployment, Wire types, accounting, ledger commits or arbitrary remote execution.

# Invariants

Authentication, visibility, commercial entitlement and current authorization are separate checks. Public access is explicit and narrowly declared. Use established security interfaces and owner decisions only. For sensitive body handling, bind the privacy binding interface to an approved scope and edition. Neither configuration nor availability alone establishes authority or an applied effect.

**File-specific invariant:** Expose only explicitly supplied non-sensitive body metadata categories and independent handling grade; absent disclosure evidence gives an unavailable observation, not raw body content.

# Integration

```text
independent authentication, access decisions and scoped policy
   ↓
sensitive body handling
   ↓
authorized request admission
```

Preserve original scoped source and exact evidence; registered, authorized, admitted, delivered, applied and independently confirmed are distinct.

# Scalability

No semantic limit is imposed on eligible sensitive body handling work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

**File-specific proposed acceptance (NotRun):** Two inert report descriptors with classification label Sample and one supplied disclosure evidence Unknown; returned report must omit contents entirely and preserve Unknown. No body data read or processed.

Original acceptance trace: `rust/crates/adapters/gateway/GATEWAY-ACCEPTANCE-174.md#g02`. This is design qualification only; execution and owner acceptance remain NotRun.
