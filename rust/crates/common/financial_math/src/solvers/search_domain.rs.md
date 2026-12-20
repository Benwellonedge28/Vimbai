<!-- Search domain in financial math; planned design only, no implementation claimed. -->

# Ownership

This file owns the search domain rule and qualification boundary within solvers. The pinned owner design declares `src/solvers/search_domain.rs` at line 825.

# Does not own

This file does not own source publication, business decisions, authority changes, authoritative accounting recognition or transaction posting.

# Invariants

Require finite stated supported financial interval or explicit completeness limitations. Preserve pure typed inputs, scope, method and precision. Calculation results are not business authorization, settled outcomes, recognized values or posting evidence. If approved search is [0,1], root at 2 cannot be returned as eligible; explicit domain miss differs from arithmetic overflow.

# Integration

~~~text
Explicitly scoped synthetic inputs and declared method edition
   ↓
Search domain in financial math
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

**Proposed; NotRun.** If approved search is [0,1], root at 2 cannot be returned as eligible; explicit domain miss differs from arithmetic overflow.
