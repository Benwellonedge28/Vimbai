# Ownership

This file owns the conformance module surface contract for Gateway `conformance`. The planned target `src/conformance/mod.rs` appears in the [pinned master](../../RUST-GATEWAY-DESIGN.md) at source line 2667.

Exact owning design pin: [rust/crates/adapters/gateway/RUST-GATEWAY-DESIGN.md:2667](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/adapters/gateway/RUST-GATEWAY-DESIGN.md#L2667).

# Does not own

This file does not own identity, membership and role grants, deployment, Wire types, accounting, ledger commits or arbitrary remote execution.

# Invariants

Report readiness from fresh accepted evidence only. Resource pressure may pause scoped work, not change financial results or authorization. No probing or live service tests in synthetic fixtures. Expose only the mapped local interfaces: `authentication_conformance.rs`, `cross_gateway_verification.rs`, `error_conformance.rs`, `gateway_contract_verification.rs`, `header_conformance.rs`, `manifest_conformance.rs`, `profile_conformance.rs`, `routing_conformance.rs`, `scope_conformance.rs`. Importing creates no permission, network action or configuration mutation.

**File-specific invariant:** Expose exactly gateway_contract_verification.rs, manifest_conformance.rs, routing_conformance.rs, authentication_conformance.rs, scope_conformance.rs, header_conformance.rs, error_conformance.rs, profile_conformance.rs, cross_gateway_verification.rs child descriptors; conformance reports retain per-check grades independently of overall coverage and observed runtime readiness. Direct owner-local child contracts: `authentication_conformance.rs.md`, `cross_gateway_verification.rs.md`, `error_conformance.rs.md`, `gateway_contract_verification.rs.md`, `header_conformance.rs.md`, `manifest_conformance.rs.md`, `profile_conformance.rs.md`, `routing_conformance.rs.md`, `scope_conformance.rs.md`.

# Integration

```text
registered service evidence and scoped policy budget
   ↓
conformance module surface
   ↓
operators and defensive verification
```

Preserve original scoped source and exact evidence; registered, authorized, admitted, delivered, applied and independently confirmed are distinct.

# Scalability

No semantic limit is imposed on eligible conformance module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ReadinessUnknown`, `BudgetExceeded`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `service_id`, `health_kind`, `evidence_at`, `policy_edition`, `fixture_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [G06](../../GATEWAY-ACCEPTANCE-174.md#g06) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Inspect synthetic conformance catalogue with one check NotRun and another Unknown; preserve both grades and inventory without running a live conformance test.

Original acceptance trace: `rust/crates/adapters/gateway/GATEWAY-ACCEPTANCE-174.md#g06`. This is design qualification only; execution and owner acceptance remain NotRun.
