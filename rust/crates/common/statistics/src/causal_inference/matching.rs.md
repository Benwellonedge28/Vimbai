<!-- Matching in statistics; planned design only, no implementation claimed. -->

# Ownership

This file owns the matching rule and qualification boundary within causal inference. The pinned owner design declares `src/causal_inference/matching.rs` at line 1182.

# Does not own

This file does not own source publication, business decisions, authority changes, authoritative accounting recognition or transaction posting.

# Invariants

Pin match rules and report unmatched observations. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result. With scores 0.40 and 0.43 and declared caliper 0.02, retain unmatched status instead of silently accepting distant pair.

# Integration

~~~text
Explicitly scoped synthetic inputs and declared method edition
   ↓
Matching in statistics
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

**Proposed; NotRun.** With scores 0.40 and 0.43 and declared caliper 0.02, retain unmatched status instead of silently accepting distant pair.
