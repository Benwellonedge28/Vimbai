<!-- Statistics legacy forecast mapping contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the legacy forecast mapping contract for Statistics `compatibility`. Planned Rust target `src/compatibility/legacy_forecast_mapping.rs`. The pinned Statistics design declares it at source line 1463; this is not an implemented target.

# Does not own

This file does not own access to data, user-level decisions, actuarial/medical evaluation, financial recognition, postings, physical operations, cryptographic analysis or cryptographic randomness. Use only approved qualified statistical inputs and outputs; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Preserve old illustrative outputs without presenting as qualified forecast. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

# Integration

~~~text
Existing forecasting and statistics callers
   ↓
Statistics legacy forecast mapping contract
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

**Proposed; NotRun.** **Compatibility, disclosure and independent verification (NotRun).** Keep Common's existing standard-normal call shape and documented use by current consumers. At a new numerical boundary preserve legacy output separately from approved unit/domain/tolerance compatibility. Same count/sum with one row mapped to a restricted Book fails cutover; suppression cannot expose the protected value through diagnostics. Benchmarks check seeded parity before comparing measured budgets. Verify the legacy forecast mapping result tracks its own scoped evidence; an unavailable owner result stays unresolved.
