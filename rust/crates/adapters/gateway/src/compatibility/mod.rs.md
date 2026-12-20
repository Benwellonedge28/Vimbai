<!-- Src Compatibility interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `addresses_facade.rs`, `compatibility_verification.rs`, `deprecation_registry.rs`, `gateway_check_facade.rs`, `gateway_facade.rs`, `legacy_book_context_binding.rs`, `legacy_error_binding.rs`, `legacy_header_binding.rs`, `legacy_manifest_binding.rs`, `legacy_route_aliases.rs`, `mount_facade.rs`. The pinned owner design declares `src/compatibility/mod.rs` at line 2643.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Registered route, supported profile, ready service and successful effect remain distinct. Configured route selects a registered owner only, never a caller-supplied destination or arbitrary remote operation. Expose only the mapped local interfaces: `addresses_facade.rs`, `compatibility_verification.rs`, `deprecation_registry.rs`, `gateway_check_facade.rs`, `gateway_facade.rs`, `legacy_book_context_binding.rs`, `legacy_error_binding.rs`, `legacy_header_binding.rs`, `legacy_manifest_binding.rs`, `legacy_route_aliases.rs`, `mount_facade.rs`. Importing creates no permission, network action or configuration mutation. Verify the declared composition of these previously qualified child contracts: `addresses_facade.rs`, `compatibility_verification.rs`, `deprecation_registry.rs`, `gateway_check_facade.rs`, `gateway_facade.rs`, `legacy_book_context_binding.rs`, `legacy_error_binding.rs`, `legacy_header_binding.rs`, `legacy_manifest_binding.rs`, `legacy_route_aliases.rs`, `mount_facade.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved route catalogue and qualified profile evidence
   ↓
Src Compatibility interface composition
   ↓
gateway route resolution and owning service
~~~

# Scalability

No semantic limit is imposed on eligible compatibility module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RouteUnknown`, `ProfileUnsupported`, `ProviderUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `route_id`, `route_edition`, `service_ref`, `profile_id`, `availability_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A route is catalogued but absent in the local profile. Return unsupported without forwarding or presenting that route as ready. For this module, compare closure over `addresses_facade.rs`, `compatibility_verification.rs`, `deprecation_registry.rs`, `gateway_check_facade.rs`, `gateway_facade.rs`, `legacy_book_context_binding.rs`, `legacy_error_binding.rs`, `legacy_header_binding.rs`, `legacy_manifest_binding.rs`, `legacy_route_aliases.rs`, `mount_facade.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
