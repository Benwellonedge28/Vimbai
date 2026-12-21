<!-- Execution context in financial math; planned design only, no implementation claimed. -->

# Ownership

This file owns the execution context rule and qualification boundary within execution. The pinned owner design declares `src/execution/execution_context.rs` at line 857.

# Does not own

This file does not own source publication, business decisions, authority changes, authoritative accounting recognition or transaction posting.

# Invariants

Pin context, including layout-independent ordering. Preserve pure typed inputs, scope, method and precision. Calculation results are not business authorization, settled outcomes, recognized values or posting evidence. Freeze method M1 and scale six before evaluation; ambient default changes cannot alter same-context historical replay.

# Integration

~~~text
Explicitly scoped synthetic inputs and declared method edition
   ↓
Execution context in financial math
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

**Proposed; NotRun.** Freeze method M1 and scale six before evaluation; ambient default changes cannot alter same-context historical replay.
