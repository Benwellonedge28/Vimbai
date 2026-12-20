<!-- Src Compatibility interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `legacy_forecast_mapping.rs`, `legacy_normal.rs`, `legacy_numeric_mapping.rs`, `legacy_probability.rs`, `legacy_risk_mapping.rs`, `legacy_sampling_mapping.rs`, `migration_report.rs`, `schema_migration.rs`. The pinned owner design declares `src/compatibility/mod.rs` at line 1497.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Expose the declared local contracts (`legacy_forecast_mapping`, `legacy_normal`, `legacy_numeric_mapping`, `legacy_probability`, `legacy_risk_mapping`, `legacy_sampling_mapping`, `migration_report`, `schema_migration`) without performing a calculation or treating partially covered data as a qualified result. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result. Verify the declared composition of these previously qualified child contracts: `legacy_forecast_mapping.rs`, `legacy_normal.rs`, `legacy_numeric_mapping.rs`, `legacy_probability.rs`, `legacy_risk_mapping.rs`, `legacy_sampling_mapping.rs`, `migration_report.rs`, `schema_migration.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Existing forecasting and statistics callers
   ↓
Src Compatibility interface composition
   ↓
Legacy numeric adapters
~~~

# Scalability

No semantic limit is imposed on legitimate compatibility data. Respect execution budgets with bounded memory and explicit continuation, approximation or unavailability.

# Determinism

Pin dataset, method, precision and applicable seed. Order by approved schema/model, scoped immutable dataset provenance and stable concern key. Record any inherently approximate parallel/backend conformance bounds.

# Resource safety

Use safe Rust. Validate in isolated scoped fixtures and preserve old wire behavior; disclose only authorized aggregated values.

# Errors

Use typed SchemaUnsupported / ScopeDenied / MappingConflict / NotRun outcomes and retain qualified prior state. Individual statistical components must not fabricate numeric defaults for unsupported results.

# Serialization

Version boundary fields `legacy_ref`, `wire_rev`, `source_value`, `qualification`. Keep exact and bounded approximate results, units, effective scope and precision distinct. Missing is not zero or a successful result.

# Testing

**Proposed; NotRun.** Compatibility, disclosure and independent verification (NotRun). Keep Common's existing standard-normal call shape and documented use by current consumers. At a new numerical boundary preserve legacy output separately from approved unit/domain/tolerance compatibility. Same count/sum with one row mapped to a restricted Book fails cutover; suppression cannot expose the protected value through diagnostics. Benchmarks check seeded parity before comparing measured budgets. For this module, compare closure over `legacy_forecast_mapping.rs`, `legacy_normal.rs`, `legacy_numeric_mapping.rs`, `legacy_probability.rs`, `legacy_risk_mapping.rs`, `legacy_sampling_mapping.rs`, `migration_report.rs`, `schema_migration.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
