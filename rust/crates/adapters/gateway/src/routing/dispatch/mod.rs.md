# Ownership

This file owns the routing / dispatch module surface contract for Gateway `routing/dispatch`. The planned target `src/routing/dispatch/mod.rs` appears in the [pinned master](../../../RUST-GATEWAY-DESIGN.md) at source line 768.

Exact owning design pin: [rust/crates/adapters/gateway/RUST-GATEWAY-DESIGN.md:768](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/adapters/gateway/RUST-GATEWAY-DESIGN.md#L768).

# Does not own

This file does not own identity, membership and role grants, deployment, Wire types, accounting, ledger commits or arbitrary remote execution.

# Invariants

Registered route, supported profile, ready service and successful effect remain distinct. Configured route selects a registered owner only, never a caller-supplied destination or arbitrary remote operation. Expose only the mapped local interfaces: `dispatch_receipt.rs`, `dispatch_request.rs`, `handler_binding.rs`, `local_dispatch.rs`, `remote_dispatch_binding.rs`. Importing creates no permission, network action or configuration mutation.

**File-specific invariant:** Expose dispatch_request, handler_binding, local_dispatch, remote_dispatch_binding and dispatch_receipt descriptor interfaces. Catalogue inspection is not dispatch or owner commitment. Direct owner-local child contracts: `dispatch_receipt.rs.md`, `dispatch_request.rs.md`, `handler_binding.rs.md`, `local_dispatch.rs.md`, `remote_dispatch_binding.rs.md`.

# Integration

```text
approved route catalogue and qualified profile evidence
   ↓
routing / dispatch module surface
   ↓
gateway route resolution and owning service
```

Preserve original scoped source and exact evidence; registered, authorized, admitted, delivered, applied and independently confirmed are distinct.

# Scalability

No semantic limit is imposed on eligible routing / dispatch module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RouteUnknown`, `ProfileUnsupported`, `ProviderUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `route_id`, `route_edition`, `service_ref`, `profile_id`, `availability_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [G01](../../../GATEWAY-ACCEPTANCE-174.md#g01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Inspect five synthetic descriptors with dispatch observation Registered and owner receipt Unknown; preserve five entries and both statuses without dispatching anything.

Original acceptance trace: `rust/crates/adapters/gateway/GATEWAY-ACCEPTANCE-174.md#g01`. This is design qualification only; execution and owner acceptance remain NotRun.
