# Ownership

This file owns the transports / local module surface contract for Gateway `transports/local`. The planned target `src/transports/local/mod.rs` appears in the [pinned master](../../../RUST-GATEWAY-DESIGN.md) at source line 1390.

Exact owning design pin: [rust/crates/adapters/gateway/RUST-GATEWAY-DESIGN.md:1390](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/adapters/gateway/RUST-GATEWAY-DESIGN.md#L1390).

# Does not own

This file does not own identity, membership and role grants, deployment, Wire types, accounting, ledger commits or arbitrary remote execution.

# Invariants

Wire parsing and transport response prove only their respective stages. Preserve exact units, edition, explicit absence and typed failed/unknown outcomes; do not infer finance from a success code. Expose only the mapped local interfaces: `in_process_dispatch.rs`, `local_adapter.rs`, `local_authority_binding.rs`, `local_request.rs`, `local_resource_binding.rs`, `local_response.rs`, `local_scope_binding.rs`, `local_transport_verification.rs`. Importing creates no permission, network action or configuration mutation.

**File-specific invariant:** Expose exactly local_adapter.rs, local_request.rs, local_response.rs, in_process_dispatch.rs, local_authority_binding.rs, local_scope_binding.rs, local_resource_binding.rs, local_transport_verification.rs child descriptors; local adapter and dispatch descriptions do not establish authority or owner effect; unavailable required evidence blocks qualification. Direct owner-local child contracts: `in_process_dispatch.rs.md`, `local_adapter.rs.md`, `local_authority_binding.rs.md`, `local_request.rs.md`, `local_resource_binding.rs.md`, `local_response.rs.md`, `local_scope_binding.rs.md`, `local_transport_verification.rs.md`.

# Integration

```text
typed authorized request and registered response schema
   ↓
transports / local module surface
   ↓
approved consumer and owner handlers
```

Preserve original scoped source and exact evidence; registered, authorized, admitted, delivered, applied and independently confirmed are distinct.

# Scalability

No semantic limit is imposed on eligible transports / local module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedSchema`, `InvalidInput`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `schema_id`, `request_id`, `content_type`, `outcome_kind`, `owner_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [G03](../../../GATEWAY-ACCEPTANCE-174.md#g03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Inspect synthetic local catalogue with adapter Present and local authority Unknown, preserve separate marks and nonqualified result without local execution.

Original acceptance trace: `rust/crates/adapters/gateway/GATEWAY-ACCEPTANCE-174.md#g03`. This is design qualification only; execution and owner acceptance remain NotRun.
