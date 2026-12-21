<!-- Coefficient in statistics; planned design only, no implementation claimed. -->

# Ownership

This file owns the coefficient rule and qualification boundary within regression. The pinned owner design declares `src/regression/coefficient.rs` at line 835.

# Does not own

This file does not own source publication, business decisions, authority changes, authoritative accounting recognition or transaction posting.

# Invariants

Retain feature order, units and uncertainty. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result. Slope 2 metres per hour and intercept 1 metre cannot both serialize with the same unit; keep order and an unavailable interval distinct from zero width.

# Integration

~~~text
Explicitly scoped synthetic inputs and declared method edition
   ↓
Coefficient in statistics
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

**Proposed; NotRun.** Slope 2 metres per hour and intercept 1 metre cannot both serialize with the same unit; keep order and an unavailable interval distinct from zero width.
