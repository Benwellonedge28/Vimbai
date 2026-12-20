<!-- Multiple roots in financial math; planned design only, no implementation claimed. -->

# Ownership

This file owns the multiple roots rule and qualification boundary within solvers. The pinned owner design declares `src/solvers/multiple_roots.rs` at line 831.

# Does not own

This file does not own source publication, business decisions, authority changes, authoritative accounting recognition or transaction posting.

# Invariants

Return qualified candidates or explicit ambiguity, avoid selecting merely first. Preserve pure typed inputs, scope, method and precision. Calculation results are not business authorization, settled outcomes, recognized values or posting evidence. Given purely synthetic flows -100,230,-132 at periods 0,1,2, NPV vanishes at 10% and 20%; report both within stated search coverage rather than silently selecting one.

# Integration

~~~text
Explicitly scoped synthetic inputs and declared method edition
   ↓
Multiple roots in financial math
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

**Proposed; NotRun.** Given purely synthetic flows -100,230,-132 at periods 0,1,2, NPV vanishes at 10% and 20%; report both within stated search coverage rather than silently selecting one.
