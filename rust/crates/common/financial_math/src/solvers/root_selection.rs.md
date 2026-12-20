<!-- Root selection in financial math; planned design only, no implementation claimed. -->

# Ownership

This file owns the root selection rule and qualification boundary within solvers. The pinned owner design declares `src/solvers/root_selection.rs` at line 834.

# Does not own

This file does not own source publication, business decisions, authority changes, authoritative accounting recognition or transaction posting.

# Invariants

Apply approved explicit financial selection policy or return ambiguous. Preserve pure typed inputs, scope, method and precision. Calculation results are not business authorization, settled outcomes, recognized values or posting evidence. For roots 1 and 3, require declared selection convention or report ambiguity. Reordering input cannot alter choice under same convention.

# Integration

~~~text
Explicitly scoped synthetic inputs and declared method edition
   ↓
Root selection in financial math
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

**Proposed; NotRun.** For roots 1 and 3, require declared selection convention or report ambiguity. Reordering input cannot alter choice under same convention.
