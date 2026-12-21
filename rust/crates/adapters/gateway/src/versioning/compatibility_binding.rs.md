<!-- Versioning / compatibility binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the compatibility binding contract for Gateway `versioning`. The planned target `src/versioning/compatibility_binding.rs` appears in the [pinned master](../../RUST-GATEWAY-DESIGN.md) at source line 1492.

# Does not own

This file does not own identity, membership and role grants, deployment, Wire types, accounting, ledger commits or arbitrary remote execution. No protected effect is executed here.

# Invariants

Registered route, supported profile, ready service and successful effect remain distinct. Configured route selects a registered owner only, never a caller-supplied destination or arbitrary remote operation. For compatibility binding, resolve an approved registered route, contract version and authorized owner only. Do not expand destination scope or treat a transport response as independently applied. The record describes supported shape or a qualified result only. It cannot forward a request, change access, or infer a downstream write.

# Integration

~~~text
approved route catalogue and qualified profile evidence
   ↓
Versioning / compatibility binding
   ↓
gateway route resolution and owning service
~~~

# Scalability

No semantic limit is imposed on eligible compatibility binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RouteUnknown`, `ProfileUnsupported`, `ProviderUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `route_id`, `route_edition`, `service_ref`, `profile_id`, `availability_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/versioning/compatibility_binding.rs, use an isolated fixture for this contract: For compatibility binding, resolve an approved registered route, contract version and authorized owner only. Keep count and display label equal, swap the single owner ID or edition governed here, and require an explicit incompatibility without coalescing old records.
