<!-- Confounding in statistics; planned design only, no implementation claimed. -->

# Ownership

This file owns the confounding rule and qualification boundary within causal inference. The pinned owner design declares `src/causal_inference/confounding.rs` at line 1180.

# Does not own

This file does not own source publication, business decisions, authority changes, authoritative accounting recognition or transaction posting.

# Invariants

Declare observed/unobserved limitations; not proof eliminated. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result. For synthetic strata A and B where both within-stratum differences are zero but pooled means differ, report composition sensitivity rather than assert causal effect.

# Integration

~~~text
Explicitly scoped synthetic inputs and declared method edition
   ↓
Confounding in statistics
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

**Proposed; NotRun.** For synthetic strata A and B where both within-stratum differences are zero but pooled means differ, report composition sensitivity rather than assert causal effect.
