<!-- Perpetuity convergence in financial math; planned design only, no implementation claimed. -->

# Ownership

This file owns the perpetuity convergence rule and qualification boundary within perpetuities. The pinned owner design declares `src/perpetuities/perpetuity_convergence.rs` at line 571.

# Does not own

This file does not own source publication, business decisions, authority changes, authoritative accounting recognition or transaction posting.

# Invariants

Report divergent/outside-domain separately from missing or zero value. Preserve pure typed inputs, scope, method and precision. Calculation results are not business authorization, settled outcomes, recognized values or posting evidence. Discount 4% and growth 5% refuse finite output; at discount 6% qualified finite result requires declared basis.

# Integration

~~~text
Explicitly scoped synthetic inputs and declared method edition
   ↓
Perpetuity convergence in financial math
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

**Proposed; NotRun.** Discount 4% and growth 5% refuse finite output; at discount 6% qualified finite result requires declared basis.
