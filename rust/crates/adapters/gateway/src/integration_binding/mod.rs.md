# Ownership

This file owns the integration binding module surface contract for Gateway `integration_binding`. The planned target `src/integration_binding/mod.rs` appears in the [pinned master](../../RUST-GATEWAY-DESIGN.md) at source line 2320.

Exact owning design pin: [rust/crates/adapters/gateway/RUST-GATEWAY-DESIGN.md:2320](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/adapters/gateway/RUST-GATEWAY-DESIGN.md#L2320).

# Does not own

This file does not own identity, membership and role grants, deployment, Wire types, accounting, ledger commits or arbitrary remote execution.

# Invariants

Bind only approved owned interfaces; do not arbitrate recognition, review, dispatch to arbitrary locations, or execute caller content. Delivery and domain effects remain distinct. Expose only the mapped local interfaces: `connector_operation_binding.rs`, `external_operation_binding.rs`, `external_principal_binding.rs`, `external_request_binding.rs`, `external_response_binding.rs`, `external_stream_binding.rs`, `integration_gateway_verification.rs`, `integration_scope_binding.rs`, `provider_reference_binding.rs`. Importing creates no permission, network action or configuration mutation.

**File-specific invariant:** Expose exactly external_operation_binding.rs, connector_operation_binding.rs, external_principal_binding.rs, provider_reference_binding.rs, external_request_binding.rs, external_response_binding.rs, external_stream_binding.rs, integration_scope_binding.rs, integration_gateway_verification.rs child descriptors; integration descriptor references and owner readiness observations remain independent; no catalogue activates a connector. Direct owner-local child contracts: `connector_operation_binding.rs.md`, `external_operation_binding.rs.md`, `external_principal_binding.rs.md`, `external_request_binding.rs.md`, `external_response_binding.rs.md`, `external_stream_binding.rs.md`, `integration_gateway_verification.rs.md`, `integration_scope_binding.rs.md`, `provider_reference_binding.rs.md`.

# Integration

```text
approved typed owner request and audience policy
   ↓
integration binding module surface
   ↓
scoped recipient and qualified domain service
```

Preserve original scoped source and exact evidence; registered, authorized, admitted, delivered, applied and independently confirmed are distinct.

# Scalability

No semantic limit is imposed on eligible integration binding module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DestinationUnapproved`, `ProjectionDenied`, `EffectUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `capability_ref`, `operation_id`, `projection_edition`, `audience_ref`, `owner_effect_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [G05](../../GATEWAY-ACCEPTANCE-174.md#g05) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Inspect synthetic integration catalogue with connector declaration Present and owner operation Unknown; retain all entries without authenticating or invoking a connector.

Original acceptance trace: `rust/crates/adapters/gateway/GATEWAY-ACCEPTANCE-174.md#g05`. This is design qualification only; execution and owner acceptance remain NotRun.
