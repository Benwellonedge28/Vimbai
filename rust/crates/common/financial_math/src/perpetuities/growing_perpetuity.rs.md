<!-- Growing perpetuity in financial math; planned design only, no implementation claimed. -->

# Ownership

This file owns the growing perpetuity rule and qualification boundary within perpetuities. The pinned owner design declares `src/perpetuities/growing_perpetuity.rs` at line 568.

# Does not own

This file does not own source publication, business decisions, authority changes, authoritative accounting recognition or transaction posting.

# Invariants

Require convergent supported growth and discount relationship; no arbitrary finite fallback. Preserve pure typed inputs, scope, method and precision. Calculation results are not business authorization, settled outcomes, recognized values or posting evidence. For first payment 5, discount 10%, growth 5%, value is 100. When growth equals discount model does not converge.

# Integration

~~~text
Explicitly scoped synthetic inputs and declared method edition
   ↓
Growing perpetuity in financial math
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

**Proposed; NotRun.** For first payment 5, discount 10%, growth 5%, value is 100. When growth equals discount model does not converge.
