<!-- Src Manifest Validation interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `ambiguous_route_detection.rs`, `duplicate_detection.rs`, `handler_consistency.rs`, `invalid_prefix_detection.rs`, `profile_consistency.rs`. The pinned owner design declares `src/manifest/validation/mod.rs` at line 600.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Registered route, supported profile, ready service and successful effect remain distinct. Configured route selects a registered owner only, never a caller-supplied destination or arbitrary remote operation. Expose only the mapped local interfaces: `ambiguous_route_detection.rs`, `duplicate_detection.rs`, `handler_consistency.rs`, `invalid_prefix_detection.rs`, `profile_consistency.rs`. Importing creates no permission, network action or configuration mutation. Verify the declared composition of these previously qualified child contracts: `ambiguous_route_detection.rs`, `duplicate_detection.rs`, `handler_consistency.rs`, `invalid_prefix_detection.rs`, `profile_consistency.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved route catalogue and qualified profile evidence
   ↓
Src Manifest Validation interface composition
   ↓
gateway route resolution and owning service
~~~

# Scalability

No semantic limit is imposed on eligible manifest / validation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RouteUnknown`, `ProfileUnsupported`, `ProviderUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `route_id`, `route_edition`, `service_ref`, `profile_id`, `availability_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A route is catalogued but absent in the local profile. Return unsupported without forwarding or presenting that route as ready. For this module, compare closure over `ambiguous_route_detection.rs`, `duplicate_detection.rs`, `handler_consistency.rs`, `invalid_prefix_detection.rs`, `profile_consistency.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
