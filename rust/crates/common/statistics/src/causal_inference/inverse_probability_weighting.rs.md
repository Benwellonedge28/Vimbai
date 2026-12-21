<!-- Inverse probability weighting in statistics; planned design only, no implementation claimed. -->

# Ownership

This file owns the inverse probability weighting rule and qualification boundary within causal inference. The pinned owner design declares `src/causal_inference/inverse_probability_weighting.rs` at line 1183.

# Does not own

This file does not own source publication, business decisions, authority changes, authoritative accounting recognition or transaction posting.

# Invariants

Check overlap and qualified weights/capping. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result. For two selected records with probabilities 0.25 and 0.5, inverse weights are 4 and 2 under declared unstabilized rule. Probability zero has no valid reciprocal.

# Integration

~~~text
Explicitly scoped synthetic inputs and declared method edition
   ↓
Inverse probability weighting in statistics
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

**Proposed; NotRun.** For two selected records with probabilities 0.25 and 0.5, inverse weights are 4 and 2 under declared unstabilized rule. Probability zero has no valid reciprocal.
