<!-- Src Discovery interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `automation_catalogue_binding.rs`, `calculator_catalogue_binding.rs`, `capability_catalogue.rs`, `discovery_verification.rs`, `document_catalogue_binding.rs`, `openapi_binding.rs`, `schema_discovery.rs`, `service_catalogue_binding.rs`. The pinned owner design declares `src/discovery/mod.rs` at line 4157.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Registered routes, enabled profile and actual owner readiness are independent. Preserve explicit legacy response shapes and fail typed for unsupported versions. Expose only mapped local interfaces: `automation_catalogue_binding.rs`, `calculator_catalogue_binding.rs`, `capability_catalogue.rs`, `discovery_verification.rs`, `document_catalogue_binding.rs`, `openapi_binding.rs`, `operation_catalogue.rs`, `route_catalogue.rs`, `schema_discovery.rs`, `service_catalogue_binding.rs`. Imports perform no work and confer no authority. Verify the declared composition of these previously qualified child contracts: `automation_catalogue_binding.rs`, `calculator_catalogue_binding.rs`, `capability_catalogue.rs`, `discovery_verification.rs`, `document_catalogue_binding.rs`, `openapi_binding.rs`, `schema_discovery.rs`, `service_catalogue_binding.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
validated runtime profile and registered route manifest
   ↓
Src Discovery interface composition
   ↓
API startup and health presentation
~~~

# Scalability

No semantic limit is imposed on eligible discovery module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedEdition`, `DependencyUnavailable`, `RouteNotDeclared`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `service_id`, `manifest_revision`, `schema_edition`, `profile_ref`, `readiness_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A local profile omits an otherwise registered service: the qualified path returns unsupported without fabricating ready or forwarding elsewhere. For this module, compare closure over `automation_catalogue_binding.rs`, `calculator_catalogue_binding.rs`, `capability_catalogue.rs`, `discovery_verification.rs`, `document_catalogue_binding.rs`, `openapi_binding.rs`, `schema_discovery.rs`, `service_catalogue_binding.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
