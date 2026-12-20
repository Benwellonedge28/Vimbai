<!-- Legacy probability in statistics; planned design only, no implementation claimed. -->

# Ownership

This file owns the legacy probability rule and qualification boundary within compatibility. The pinned owner design declares `src/compatibility/legacy_probability.rs` at line 1499.

# Does not own

This file does not own source publication, business decisions, authority changes, authoritative accounting recognition or transaction posting.

# Invariants

Distinguish old defaults from independently qualified exact observations. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result. Check known legacy probability inputs at zero and one; preserve old behavior separately from qualified out-of-range refusal at 1.01.

# Integration

~~~text
Explicitly scoped synthetic inputs and declared method edition
   ↓
Legacy probability in statistics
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

**Proposed; NotRun.** Check known legacy probability inputs at zero and one; preserve old behavior separately from qualified out-of-range refusal at 1.01.
