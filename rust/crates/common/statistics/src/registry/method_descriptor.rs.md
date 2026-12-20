<!-- Method descriptor scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the method descriptor contract for Statistics `registry`. The pinned owner design declares `src/registry/method_descriptor.rs` at line 1435.

# Does not own

This file does not own claiming population representativeness, causal authority, clinical or investment advice, or downstream operational effects.

# Invariants

Expose declared metadata separate from method execution. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

# Integration

~~~text
Approved immutable statistical methods
   ↓
Method descriptor scoped evidence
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

**Proposed; NotRun.** Two editions have the same displayed method label but one reports a weighted basis. Preserve provenance and documented estimator conventions instead of sharing an implicit default.
