<!-- Src Registry interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `custom_method_definition.rs`, `distribution_registry.rs`, `method_capabilities.rs`, `method_descriptor.rs`, `method_registry.rs`, `method_versioning.rs`, `model_definition_registry.rs`, `registry_snapshot.rs`, `registry_validation.rs`. The pinned owner design declares `src/registry/mod.rs` at line 1431.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Expose the declared local contracts (`custom_method_definition`, `distribution_registry`, `method_capabilities`, `method_descriptor`, `method_registry`, `method_versioning`, `model_definition_registry`, `registry_snapshot`, `registry_validation`) without performing a calculation or treating partially covered data as a qualified result. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result. Verify the declared composition of these previously qualified child contracts: `custom_method_definition.rs`, `distribution_registry.rs`, `method_capabilities.rs`, `method_descriptor.rs`, `method_registry.rs`, `method_versioning.rs`, `model_definition_registry.rs`, `registry_snapshot.rs`, `registry_validation.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Approved immutable statistical methods
   ↓
Src Registry interface composition
   ↓
Versioned statistical registry
~~~

# Scalability

No semantic limit is imposed on legitimate registry data. Respect execution budgets with bounded memory and explicit continuation, approximation or unavailability.

# Determinism

Pin dataset, method, precision and applicable seed. Order by approved schema/model, scoped immutable dataset provenance and stable concern key. Record any inherently approximate parallel/backend conformance bounds.

# Resource safety

Use safe Rust. Validate in isolated scoped fixtures and preserve old wire behavior; disclose only authorized aggregated values.

# Errors

Use typed SchemaUnsupported / ScopeDenied / MappingConflict / NotRun outcomes and retain qualified prior state. Individual statistical components must not fabricate numeric defaults for unsupported results.

# Serialization

Version boundary fields `registry_ref`, `method_id`, `edition`, `scope`. Keep exact and bounded approximate results, units, effective scope and precision distinct. Missing is not zero or a successful result.

# Testing

**Proposed; NotRun.** Compatibility, disclosure and independent verification (NotRun). Keep Common's existing standard-normal call shape and documented use by current consumers. At a new numerical boundary preserve legacy output separately from approved unit/domain/tolerance compatibility. Same count/sum with one row mapped to a restricted Book fails cutover; suppression cannot expose the protected value through diagnostics. Benchmarks check seeded parity before comparing measured budgets. For this module, compare closure over `custom_method_definition.rs`, `distribution_registry.rs`, `method_capabilities.rs`, `method_descriptor.rs`, `method_registry.rs`, `method_versioning.rs`, `model_definition_registry.rs`, `registry_snapshot.rs`, `registry_validation.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
