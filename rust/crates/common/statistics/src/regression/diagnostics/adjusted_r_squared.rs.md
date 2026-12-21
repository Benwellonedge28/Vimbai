<!-- Adjusted r squared in statistics; planned design only, no implementation claimed. -->

# Ownership

This file owns the adjusted r squared rule and qualification boundary within regression. The pinned owner design declares `src/regression/diagnostics/adjusted_r_squared.rs` at line 887.

# Does not own

This file does not own source publication, business decisions, authority changes, authoritative accounting recognition or transaction posting.

# Invariants

Use matching intercept and eligible degrees-of-freedom. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result. With n=10, p=2 non-intercept predictors and R²=0.8, return 1-0.2×9/7 approximately 0.742857. For n=3 with p=2 there is no residual degree of freedom.

# Integration

~~~text
Explicitly scoped synthetic inputs and declared method edition
   ↓
Adjusted r squared in statistics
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

**Proposed; NotRun.** With n=10, p=2 non-intercept predictors and R²=0.8, return 1-0.2×9/7 approximately 0.742857. For n=3 with p=2 there is no residual degree of freedom.
