<!-- Link function in statistics; planned design only, no implementation claimed. -->

# Ownership

This file owns the link function rule and qualification boundary within regression. The pinned owner design declares `src/regression/generalised/link_function.rs` at line 855.

# Does not own

This file does not own source publication, business decisions, authority changes, authoritative accounting recognition or transaction posting.

# Invariants

Declare domain and inverse-link predictions explicitly. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result. For log link with mean 2, link is ln(2), and inverse at ln(2) recovers 2 within declared tolerance; mean zero is outside the log-link domain.

# Integration

~~~text
Explicitly scoped synthetic inputs and declared method edition
   ↓
Link function in statistics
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

**Proposed; NotRun.** For log link with mean 2, link is ln(2), and inverse at ln(2) recovers 2 within declared tolerance; mean zero is outside the log-link domain.
