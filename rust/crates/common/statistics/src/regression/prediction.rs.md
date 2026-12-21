<!-- Prediction in statistics; planned design only, no implementation claimed. -->

# Ownership

This file owns the prediction rule and qualification boundary within regression. The pinned owner design declares `src/regression/prediction.rs` at line 837.

# Does not own

This file does not own source publication, business decisions, authority changes, authoritative accounting recognition or transaction posting.

# Invariants

Apply model and preprocessing versions, expose domain/extrapolation. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result. For intercept 1 and length coefficient 2, length 3 predicts 7, not an observed 7. Missing length cannot silently act as zero.

# Integration

~~~text
Explicitly scoped synthetic inputs and declared method edition
   ↓
Prediction in statistics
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

**Proposed; NotRun.** For intercept 1 and length coefficient 2, length 3 predicts 7, not an observed 7. Missing length cannot silently act as zero.
