<!-- Simple linear in statistics; planned design only, no implementation claimed. -->

# Ownership

This file owns the simple linear rule and qualification boundary within regression. The pinned owner design declares `src/regression/linear/simple_linear.rs` at line 841.

# Does not own

This file does not own source publication, business decisions, authority changes, authoritative accounting recognition or transaction posting.

# Invariants

Require varied predictor and compatible outcome scope. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result. For x=[0,1,2] and y=[1,3,5], fit intercept 1 and slope 2. Repeating one x value for all three makes slope unidentifiable.

# Integration

~~~text
Explicitly scoped synthetic inputs and declared method edition
   ↓
Simple linear in statistics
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

**Proposed; NotRun.** For x=[0,1,2] and y=[1,3,5], fit intercept 1 and slope 2. Repeating one x value for all three makes slope unidentifiable.
