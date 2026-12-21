<!-- Logistic in statistics; planned design only, no implementation claimed. -->

# Ownership

This file owns the logistic rule and qualification boundary within regression. The pinned owner design declares `src/regression/generalised/logistic.rs` at line 850.

# Does not own

This file does not own source publication, business decisions, authority changes, authoritative accounting recognition or transaction posting.

# Invariants

Use approved business/synthetic binary labels and convergence qualification. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result. A linear predictor of zero yields probability 0.5. Unknown input remains unknown rather than an imputed zero predictor.

# Integration

~~~text
Explicitly scoped synthetic inputs and declared method edition
   ↓
Logistic in statistics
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

**Proposed; NotRun.** A linear predictor of zero yields probability 0.5. Unknown input remains unknown rather than an imputed zero predictor.
