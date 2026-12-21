<!-- Poisson in statistics; planned design only, no implementation claimed. -->

# Ownership

This file owns the poisson rule and qualification boundary within regression. The pinned owner design declares `src/regression/generalised/poisson.rs` at line 852.

# Does not own

This file does not own source publication, business decisions, authority changes, authoritative accounting recognition or transaction posting.

# Invariants

Validate count/exposure offset and overdispersion evidence. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result. For log link and linear predictor ln(4), expected count is 4, not four observed records. Explicitly distinguish fit coverage from an observed zero.

# Integration

~~~text
Explicitly scoped synthetic inputs and declared method edition
   ↓
Poisson in statistics
   ↓
Qualified arithmetic or statistical outcome and separate evidence
~~~

# Scalability

Bound working resources and preserve exact or already qualified output, without arbitrary cardinality caps.

# Determinism

Freeze complete input, method, edition, units and declared rounding, ordering or approximation policy.

# Resource safety

Use safe Rust and checked numeric operations; incomplete or approximate outcomes remain visibly qualified.

# Errors

Distinguish InvalidInput, MissingBasis, IncompatibleEdition, CapacityExceeded and Incomplete rather than substituting defaults.

# Serialization

Carry exact or approximate numbers, method edition, input basis, status and diagnostics separately.

# Testing

**Proposed; NotRun.** For log link and linear predictor ln(4), expected count is 4, not four observed records. Explicitly distinguish fit coverage from an observed zero.
