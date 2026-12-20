<!-- Seasonal anomaly in statistics; planned design only, no implementation claimed. -->

# Ownership

This file owns the seasonal anomaly rule and qualification boundary within anomaly. The pinned owner design declares `src/anomaly/seasonal_anomaly.rs` at line 1152.

# Does not own

This file does not own source publication, business decisions, authority changes, authoritative accounting recognition or transaction posting.

# Invariants

Compare compatible season and trend/coverage. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result. Compare first-period observation 13 to first-period reference 10, not second-period reference 20; preserve seasonal key and missing comparable season.

# Integration

~~~text
Explicitly scoped synthetic inputs and declared method edition
   ↓
Seasonal anomaly in statistics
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

**Proposed; NotRun.** Compare first-period observation 13 to first-period reference 10, not second-period reference 20; preserve seasonal key and missing comparable season.
