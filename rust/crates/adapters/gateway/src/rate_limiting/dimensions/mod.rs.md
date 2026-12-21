# Ownership

This file owns the rate limiting / dimensions module surface contract for Gateway `rate_limiting/dimensions`. The planned target `src/rate_limiting/dimensions/mod.rs` appears in the [pinned master](../../../RUST-GATEWAY-DESIGN.md) at source line 1675.

Exact planned placement: [pinned master](../../../RUST-GATEWAY-DESIGN.md) at source line 1675; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own identity, membership and role grants, deployment, Wire types, accounting, ledger commits or arbitrary remote execution.

# Invariants

Report readiness from fresh accepted evidence only. Resource pressure may pause scoped work, not change financial results or authorization. No probing or live service tests in synthetic fixtures. Expose only the mapped local interfaces: `anonymous_dimension.rs`, `book_dimension.rs`, `device_dimension.rs`, `endpoint_dimension.rs`, `organisation_dimension.rs`, `principal_dimension.rs`. Importing creates no permission, network action or configuration mutation.

Reconciliation rule: Rate-limiting dimensions catalogue distinguishes the named administrative dimension types, their declared scope and edition from actual measured volume. Direct child contracts: `anonymous_dimension.rs`, `book_dimension.rs`, `device_dimension.rs`, `endpoint_dimension.rs`, `organisation_dimension.rs`, `principal_dimension.rs`.

# Integration

```text
registered service evidence and scoped policy budget
   ↓
rate limiting / dimensions module surface
   ↓
operators and defensive verification
```

Preserve original scoped source and exact evidence; registered, authorized, admitted, delivered, applied and independently confirmed are distinct.

# Scalability

No semantic limit is imposed on eligible rate limiting / dimensions module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ReadinessUnknown`, `BudgetExceeded`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `service_id`, `health_kind`, `evidence_at`, `policy_edition`, `fixture_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Synthetic catalogue declares endpoint and organisation dimensions; no count observations exist; summary lists two dimensions and unknown measurement, not zero usage.

Apply [G06](../../../GATEWAY-ACCEPTANCE-174.md#g06) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
