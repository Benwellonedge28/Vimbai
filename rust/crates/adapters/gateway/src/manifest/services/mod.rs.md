# Ownership

This file owns the manifest / services module surface contract for Gateway `manifest/services`. The planned target `src/manifest/services/mod.rs` appears in the [pinned master](../../../RUST-GATEWAY-DESIGN.md) at source line 584.

Exact planned placement: [pinned master](../../../RUST-GATEWAY-DESIGN.md) at source line 584; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own identity, membership and role grants, deployment, Wire types, accounting, ledger commits or arbitrary remote execution.

# Invariants

Registered route, supported profile, ready service and successful effect remain distinct. Configured route selects a registered owner only, never a caller-supplied destination or arbitrary remote operation. Expose only the mapped local interfaces: `service_capabilities.rs`, `service_descriptor.rs`, `service_identity.rs`, `service_mount.rs`, `service_validation.rs`. Importing creates no permission, network action or configuration mutation.

Reconciliation rule: Service manifest namespace distinguishes registered service identity, mount description and advertised capabilities from observed availability. Direct child contracts: `service_capabilities.rs`, `service_descriptor.rs`, `service_identity.rs`, `service_mount.rs`, `service_validation.rs`.

# Integration

```text
approved route catalogue and qualified profile evidence
   ↓
manifest / services module surface
   ↓
gateway route resolution and owning service
```

Preserve original scoped source and exact evidence; registered, authorized, admitted, delivered, applied and independently confirmed are distinct.

# Scalability

No semantic limit is imposed on eligible manifest / services module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RouteUnknown`, `ProfileUnsupported`, `ProviderUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `route_id`, `route_edition`, `service_ref`, `profile_id`, `availability_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Fixture service S has two advertised capabilities and mount M without availability evidence; catalogue preserves both capabilities and availability unverified.

Apply [G01](../../../GATEWAY-ACCEPTANCE-174.md#g01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
