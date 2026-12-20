<!-- Calculation id in financial math; planned design only, no implementation claimed. -->

# Ownership

This file owns the calculation id rule and qualification boundary within identity. The pinned owner design declares `src/identity/calculation_id.rs` at line 390.

# Does not own

This file does not own source publication, business decisions, authority changes, authoritative accounting recognition or transaction posting.

# Invariants

Use stable scoped request identity across reproducible evaluations. Preserve pure typed inputs, scope, method and precision. Calculation results are not business authorization, settled outcomes, recognized values or posting evidence. Retry original request R with same edition points to one identity; R reused for changed scoped input reports conflict.

# Integration

~~~text
Explicitly scoped synthetic inputs and declared method edition
   ↓
Calculation id in financial math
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

**Proposed; NotRun.** Retry original request R with same edition points to one identity; R reused for changed scoped input reports conflict.
