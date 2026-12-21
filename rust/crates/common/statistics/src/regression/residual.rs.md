<!-- Residual in statistics; planned design only, no implementation claimed. -->

# Ownership

This file owns the residual rule and qualification boundary within regression. The pinned owner design declares `src/regression/residual.rs` at line 836.

# Does not own

This file does not own source publication, business decisions, authority changes, authoritative accounting recognition or transaction posting.

# Invariants

Use corresponding aligned observed/predicted rows and sign convention. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result. Observed 8 and predicted 5 under observed-minus-predicted convention yield residual +3. Missing observed response does not qualify residual zero.

# Integration

~~~text
Explicitly scoped synthetic inputs and declared method edition
   ↓
Residual in statistics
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

**Proposed; NotRun.** Observed 8 and predicted 5 under observed-minus-predicted convention yield residual +3. Missing observed response does not qualify residual zero.
