<!-- Solver request in financial math; planned design only, no implementation claimed. -->

# Ownership

This file owns the solver request rule and qualification boundary within solvers. The pinned owner design declares `src/solvers/solver_request.rs` at line 822.

# Does not own

This file does not own source publication, business decisions, authority changes, authoritative accounting recognition or transaction posting.

# Invariants

Validate pure financially scoped equation, inputs, tolerance and supported domain. Preserve pure typed inputs, scope, method and precision. Calculation results are not business authorization, settled outcomes, recognized values or posting evidence. A rate request with explicit [0,0.5] domain and 0.000001 tolerance preserves both unchanged in replay; missing tolerance is not replaced with ambient backend default.

# Integration

~~~text
Explicitly scoped synthetic inputs and declared method edition
   ↓
Solver request in financial math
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

**Proposed; NotRun.** A rate request with explicit [0,0.5] domain and 0.000001 tolerance preserves both unchanged in replay; missing tolerance is not replaced with ambient backend default.
