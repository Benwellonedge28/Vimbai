<!-- Polynomial in statistics; planned design only, no implementation claimed. -->

# Ownership

This file owns the polynomial rule and qualification boundary within regression. The pinned owner design declares `src/regression/linear/polynomial.rs` at line 843.

# Does not own

This file does not own source publication, business decisions, authority changes, authoritative accounting recognition or transaction posting.

# Invariants

Pin expansion degree, scaling and extrapolation limits. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result. For x=0,1,2 and y=1,4,9, degree-two basis [1,x,x²] yields coefficients [1,2,1]. An incompatible polynomial basis edition must not reuse them by position.

# Integration

~~~text
Explicitly scoped synthetic inputs and declared method edition
   ↓
Polynomial in statistics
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

**Proposed; NotRun.** For x=0,1,2 and y=1,4,9, degree-two basis [1,x,x²] yields coefficients [1,2,1]. An incompatible polynomial basis edition must not reuse them by position.
