<!-- Method lookup in financial math; planned design only, no implementation claimed. -->

# Ownership

This file owns the method lookup rule and qualification boundary within methods. The pinned owner design declares `src/methods/method_lookup.rs` at line 884.

# Does not own

This file does not own source publication, business decisions, authority changes, authoritative accounting recognition or transaction posting.

# Invariants

Resolve qualified version or typed no-match, not latest silently. Preserve pure typed inputs, scope, method and precision. Calculation results are not business authorization, settled outcomes, recognized values or posting evidence. Two revisions with same label must resolve through explicit revision or cutoff. Missing basis cannot silently select newer edition.

# Integration

~~~text
Explicitly scoped synthetic inputs and declared method edition
   ↓
Method lookup in financial math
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

**Proposed; NotRun.** Two revisions with same label must resolve through explicit revision or cutoff. Missing basis cannot silently select newer edition.
