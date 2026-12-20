<!-- Cardinality estimation in statistics; planned design only, no implementation claimed. -->

# Ownership

This file owns the cardinality estimation rule and qualification boundary within approximation. The pinned owner design declares `src/approximation/cardinality_estimation.rs` at line 1398.

# Does not own

This file does not own source publication, business decisions, authority changes, authoritative accounting recognition or transaction posting.

# Invariants

Retain approximate distinct-count qualifier separate from precise counts. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result. For rows A,A,B, exact distinct cardinality is two. A qualified estimate records declared error contract and does not serialize as exact.

# Integration

~~~text
Explicitly scoped synthetic inputs and declared method edition
   ↓
Cardinality estimation in statistics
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

**Proposed; NotRun.** For rows A,A,B, exact distinct cardinality is two. A qualified estimate records declared error contract and does not serialize as exact.
