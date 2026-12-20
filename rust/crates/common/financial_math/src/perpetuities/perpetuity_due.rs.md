<!-- Perpetuity due in financial math; planned design only, no implementation claimed. -->

# Ownership

This file owns the perpetuity due rule and qualification boundary within perpetuities. The pinned owner design declares `src/perpetuities/perpetuity_due.rs` at line 570.

# Does not own

This file does not own source publication, business decisions, authority changes, authoritative accounting recognition or transaction posting.

# Invariants

Use defined first-payment instant independent of ordinary end timing. Preserve pure typed inputs, scope, method and precision. Calculation results are not business authorization, settled outcomes, recognized values or posting evidence. Payment 10 now and each period at rate 0.10 has due value 110; ordinary next-period timing gives 100.

# Integration

~~~text
Explicitly scoped synthetic inputs and declared method edition
   ↓
Perpetuity due in financial math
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

**Proposed; NotRun.** Payment 10 now and each period at rate 0.10 has due value 110; ordinary next-period timing gives 100.
