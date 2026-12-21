# Ownership

This file owns the profiles module surface contract for Gateway `profiles`. The planned target `src/profiles/mod.rs` appears in the [pinned master](../../RUST-GATEWAY-DESIGN.md) at source line 793.

Exact repository placement verified against [pinned master](../../RUST-GATEWAY-DESIGN.md) line 793 for `rust/crates/adapters/gateway/src/profiles/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own identity, membership and role grants, deployment, Wire types, accounting, ledger commits or arbitrary remote execution.

# Invariants

Registered route, supported profile, ready service and successful effect remain distinct. Configured route selects a registered owner only, never a caller-supplied destination or arbitrary remote operation. Expose only the mapped local interfaces: `deployment_profile.rs`, `enforcement/`, `profile_capability_binding.rs`, `profile_identity.rs`, `profile_revision.rs`, `profile_service_binding.rs`, `profile_validation.rs`, `resolution/`. Importing creates no permission, network action or configuration mutation.

Reconciliation rule: Expose only the eight direct profile child interfaces as inert descriptor records: deployment_profile, profile_identity, profile_revision, profile_capability_binding, profile_service_binding, profile_validation, resolution and enforcement; a profile identifier is not observed readiness.

Exact direct planned child contracts: `deployment_profile.rs.md`, `enforcement/mod.rs.md`, `profile_capability_binding.rs.md`, `profile_identity.rs.md`, `profile_revision.rs.md`, `profile_service_binding.rs.md`, `profile_validation.rs.md`, `resolution/mod.rs.md`.

# Integration

```text
approved route catalogue and qualified profile evidence
   ↓
profiles module surface
   ↓
gateway route resolution and owning service
```

Preserve original scoped source and exact evidence; registered, authorized, admitted, delivered, applied and independently confirmed are distinct.

# Scalability

No semantic limit is imposed on eligible profiles module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RouteUnknown`, `ProfileUnsupported`, `ProviderUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `route_id`, `route_edition`, `service_ref`, `profile_id`, `availability_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A synthetic profile descriptor P lists service S with catalogue status present and readiness Unknown. The façade reports P and S separately and retains Unknown; catalogue inspection schedules no request.

Case trace: [g01](../../GATEWAY-ACCEPTANCE-174.md#g01).

Apply [G01](../../GATEWAY-ACCEPTANCE-174.md#g01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
