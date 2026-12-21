<!-- Method capabilities scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the method capabilities contract for Statistics `registry`. The pinned owner design declares `src/registry/method_capabilities.rs` at line 1436.

# Does not own

This file does not own claiming population representativeness, causal authority, clinical or investment advice, or downstream operational effects.

# Invariants

Record approved support, domain and qualification. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result.

# Integration

~~~text
Approved immutable statistical methods
   ↓
Method capabilities scoped evidence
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

**Proposed; NotRun.** A method edition advertises weighted inputs but reports no support for missing observations. This distinguishes advertised capability from successful computation and requires an explicit unresolved-input outcome.
