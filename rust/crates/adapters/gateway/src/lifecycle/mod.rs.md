# Ownership

This file owns the lifecycle module surface contract for Gateway `lifecycle`. The planned target `src/lifecycle/mod.rs` appears in the [pinned master](../../RUST-GATEWAY-DESIGN.md) at source line 511.

Exact planned location: [pinned master](../../RUST-GATEWAY-DESIGN.md) line 511; design only, not implementation or execution evidence.

# Does not own

This file does not own identity, membership and role grants, deployment, Wire types, accounting, ledger commits or arbitrary remote execution.

# Invariants

Registered route, supported profile, ready service and successful effect remain distinct. Configured route selects a registered owner only, never a caller-supplied destination or arbitrary remote operation. Expose only the mapped local interfaces: `activation.rs`, `configuration_loading.rs`, `configuration_reload.rs`, `draining.rs`, `gateway_state.rs`, `graceful_shutdown.rs`, `interrupted_shutdown.rs`, `lifecycle_verification.rs`, `readiness.rs`, `startup.rs`, `startup_validation.rs`. Importing creates no permission, network action or configuration mutation.

Reconciliation rule: The lifecycle read surface retains observed readiness and historical state transitions separately from configured intent or requested service changes. Exact direct child contracts: `activation.rs`, `configuration_loading.rs`, `configuration_reload.rs`, `draining.rs`, `gateway_state.rs`, `graceful_shutdown.rs`, `interrupted_shutdown.rs`, `lifecycle_verification.rs`, `readiness.rs`, `startup.rs`, `startup_validation.rs`.

# Integration

```text
approved route catalogue and qualified profile evidence
   ↓
lifecycle module surface
   ↓
gateway route resolution and owning service
```

Preserve original scoped source and exact evidence; registered, authorized, admitted, delivered, applied and independently confirmed are distinct.

# Scalability

No semantic limit is imposed on eligible lifecycle module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RouteUnknown`, `ProfileUnsupported`, `ProviderUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `route_id`, `route_edition`, `service_ref`, `profile_id`, `availability_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A service catalogue revision records a requested startup, observed not-ready status, and no activation receipt; do not report an active or ready service.

Apply [G01](../../GATEWAY-ACCEPTANCE-174.md#g01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
