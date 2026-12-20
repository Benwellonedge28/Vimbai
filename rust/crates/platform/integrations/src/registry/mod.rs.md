<!-- Src Registry interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `dependency_resolution.rs`, `integration_registry.rs`, `lookup.rs`, `registry_revision.rs`, `validation/mod.rs`. The pinned owner design declares `src/registry/mod.rs` at line 514.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Registration is metadata, not current authorization, readiness or verified outcome. Only approved data exchange with a registered provider and typed closed contracts is in scope. Expose the mapped local interfaces: `conflict_detection.rs`, `dependency_resolution.rs`, `enumeration.rs`, `integration_registry.rs`, `lifecycle/`, `lookup.rs`, `namespace.rs`, `registration.rs`, `registry_revision.rs`, `validation/`. Importing does not call a provider, dispatch delivery or apply effects. Verify the declared composition of these previously qualified child contracts: `dependency_resolution.rs`, `integration_registry.rs`, `lookup.rs`, `registry_revision.rs`, `validation/mod.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved provider registry and scoped consumer request
   ↓
Src Registry interface composition
   ↓
integration qualification
~~~

# Scalability

No semantic limit is imposed on eligible registry module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnknownConnector`, `UnsupportedContract`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `connector_id`, `provider_id`, `contract_edition`, `scope_ref`, `capability_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A registered connector lacks the requested approved contract edition. Return unsupported without contacting a provider or fabricating results. For this module, compare closure over `dependency_resolution.rs`, `integration_registry.rs`, `lookup.rs`, `registry_revision.rs`, `validation/mod.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
