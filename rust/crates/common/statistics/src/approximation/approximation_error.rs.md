<!-- Approximation error in statistics; planned design only, no implementation claimed. -->

# Ownership

This file owns the approximation error rule and qualification boundary within approximation. The pinned owner design declares `src/approximation/approximation_error.rs` at line 1394.

# Does not own

This file does not own source publication, business decisions, authority changes, authoritative accounting recognition or transaction posting.

# Invariants

Report qualified accuracy probability and versions, not exactness. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result. Reference 20 and estimate 18 have absolute error 2 and relative error 0.1. Relative error at reference zero is invalid unless defined by separate policy.

# Integration

~~~text
Explicitly scoped synthetic inputs and declared method edition
   ↓
Approximation error in statistics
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

**Proposed; NotRun.** Reference 20 and estimate 18 have absolute error 2 and relative error 0.1. Relative error at reference zero is invalid unless defined by separate policy.
