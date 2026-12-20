<!-- Design matrix in statistics; planned design only, no implementation claimed. -->

# Ownership

This file owns the design matrix rule and qualification boundary within regression. The pinned owner design declares `src/regression/design_matrix.rs` at line 834.

# Does not own

This file does not own source publication, business decisions, authority changes, authoritative accounting recognition or transaction posting.

# Invariants

Pin qualified feature encodings, intercept and training transform. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result. For ordered features [intercept,length] and row length 4, build [1,4]. An unqualified length does not become zero or shift the intercept column.

# Integration

~~~text
Explicitly scoped synthetic inputs and declared method edition
   ↓
Design matrix in statistics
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

**Proposed; NotRun.** For ordered features [intercept,length] and row length 4, build [1,4]. An unqualified length does not become zero or shift the intercept column.
