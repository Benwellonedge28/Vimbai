# Ownership

This file owns the foundation module surface contract for Gateway `foundation`. The planned target `src/foundation/mod.rs` appears in the [pinned master](../../RUST-GATEWAY-DESIGN.md) at source line 465.

Exact planned placement: [pinned master](../../RUST-GATEWAY-DESIGN.md) at source line 465; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own identity, membership and role grants, deployment, Wire types, accounting, ledger commits or arbitrary remote execution.

# Invariants

Registered route, supported profile, ready service and successful effect remain distinct. Configured route selects a registered owner only, never a caller-supplied destination or arbitrary remote operation. Expose only the mapped local interfaces: `contract_revision.rs`, `correlation_identity.rs`, `deployment_identity.rs`, `endpoint_reference.rs`, `gateway_identity.rs`, `gateway_instance.rs`, `invariants.rs`, `operation_reference.rs`, `protocol_reference.rs`, `request_identity.rs`, `service_reference.rs`, `temporal_context.rs`. Importing creates no permission, network action or configuration mutation.

Reconciliation rule: Foundation catalogue preserves distinct request, operation, deployment, service and correlation reference types and contract revision. Direct child contracts: `contract_revision.rs`, `correlation_identity.rs`, `deployment_identity.rs`, `endpoint_reference.rs`, `gateway_identity.rs`, `gateway_instance.rs`, `invariants.rs`, `operation_reference.rs`, `protocol_reference.rs`, `request_identity.rs`, `service_reference.rs`, `temporal_context.rs`.

# Integration

```text
approved route catalogue and qualified profile evidence
   ↓
foundation module surface
   ↓
gateway route resolution and owning service
```

Preserve original scoped source and exact evidence; registered, authorized, admitted, delivered, applied and independently confirmed are distinct.

# Scalability

No semantic limit is imposed on eligible foundation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RouteUnknown`, `ProfileUnsupported`, `ProviderUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `route_id`, `route_edition`, `service_ref`, `profile_id`, `availability_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Synthetic service and operation share label X; inventory distinguishes their reference types and retains revision metadata without reporting either executed.

Apply [G01](../../GATEWAY-ACCEPTANCE-174.md#g01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
