<!-- Approximation contract in statistics; planned design only, no implementation claimed. -->

# Ownership

This file owns the approximation contract rule and qualification boundary within approximation. The pinned owner design declares `src/approximation/approximation_contract.rs` at line 1393.

# Does not own

This file does not own source publication, business decisions, authority changes, authoritative accounting recognition or transaction posting.

# Invariants

Declare size/precision tradeoff and supported merge semantics. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result. For exact reference 100 and estimate 97, absolute error tolerance 5 passes while 2 fails; preserve declared approximation basis.

# Integration

~~~text
Explicitly scoped synthetic inputs and declared method edition
   ↓
Approximation contract in statistics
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

**Proposed; NotRun.** For exact reference 100 and estimate 97, absolute error tolerance 5 passes while 2 fails; preserve declared approximation basis.
