<!-- Root isolation in financial math; planned design only, no implementation claimed. -->

# Ownership

This file owns the root isolation rule and qualification boundary within solvers. The pinned owner design declares `src/solvers/root_isolation.rs` at line 833.

# Does not own

This file does not own source publication, business decisions, authority changes, authoritative accounting recognition or transaction posting.

# Invariants

Derive supported separate candidates only for financial rate equations; no claim exhaustive unsupported domain. Preserve pure typed inputs, scope, method and precision. Calculation results are not business authorization, settled outcomes, recognized values or posting evidence. For the same synthetic flow example, disjoint supported brackets [0.09,0.11] and [0.19,0.21] isolate two candidates; absence of a candidate outside inspected coverage is not a proof.

# Integration

~~~text
Explicitly scoped synthetic inputs and declared method edition
   ↓
Root isolation in financial math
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

**Proposed; NotRun.** For the same synthetic flow example, disjoint supported brackets [0.09,0.11] and [0.19,0.21] isolate two candidates; absence of a candidate outside inspected coverage is not a proof.
