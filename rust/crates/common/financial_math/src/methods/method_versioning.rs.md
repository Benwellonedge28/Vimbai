<!-- Method versioning in financial math; planned design only, no implementation claimed. -->

# Ownership

This file owns the method versioning rule and qualification boundary within methods. The pinned owner design declares `src/methods/method_versioning.rs` at line 885.

# Does not own

This file does not own source publication, business decisions, authority changes, authoritative accounting recognition or transaction posting.

# Invariants

Maintain definition and original applicability for prior outputs. Preserve pure typed inputs, scope, method and precision. Calculation results are not business authorization, settled outcomes, recognized values or posting evidence. Change approved rounding policy from edition A to B: replay A retains original exact output and newer defaults do not rewrite history.

# Integration

~~~text
Explicitly scoped synthetic inputs and declared method edition
   ↓
Method versioning in financial math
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

**Proposed; NotRun.** Change approved rounding policy from edition A to B: replay A retains original exact output and newer defaults do not rewrite history.
