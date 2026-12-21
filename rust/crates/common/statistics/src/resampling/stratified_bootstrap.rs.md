<!-- Stratified bootstrap in statistics; planned design only, no implementation claimed. -->

# Ownership

This file owns the stratified bootstrap rule and qualification boundary within resampling. The pinned owner design declares `src/resampling/stratified_bootstrap.rs` at line 823.

# Does not own

This file does not own source publication, business decisions, authority changes, authoritative accounting recognition or transaction posting.

# Invariants

Preserve independent stratum scopes and eligible weight basis. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result. A fixture with two rows in stratum A and three in B draws 2 and 3 with replacement independently. No draw crosses strata or changes declared stratum counts.

# Integration

~~~text
Explicitly scoped synthetic inputs and declared method edition
   ↓
Stratified bootstrap in statistics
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

**Proposed; NotRun.** A fixture with two rows in stratum A and three in B draws 2 and 3 with replacement independently. No draw crosses strata or changes declared stratum counts.
