<!-- Root bracket in financial math; planned design only, no implementation claimed. -->

# Ownership

This file owns the root bracket rule and qualification boundary within solvers. The pinned owner design declares `src/solvers/root_bracket.rs` at line 826.

# Does not own

This file does not own source publication, business decisions, authority changes, authoritative accounting recognition or transaction posting.

# Invariants

Use qualified sign/domain evidence; bracket isn't unique root proof. Preserve pure typed inputs, scope, method and precision. Calculation results are not business authorization, settled outcomes, recognized values or posting evidence. For monotone x-2, endpoints 1 and 3 bracket root; endpoints 3 and 4 fail sign-change check and do not prove globally no root.

# Integration

~~~text
Explicitly scoped synthetic inputs and declared method edition
   ↓
Root bracket in financial math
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

**Proposed; NotRun.** For monotone x-2, endpoints 1 and 3 bracket root; endpoints 3 and 4 fail sign-change check and do not prove globally no root.
