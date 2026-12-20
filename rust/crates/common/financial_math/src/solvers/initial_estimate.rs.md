<!-- Initial estimate in financial math; planned design only, no implementation claimed. -->

# Ownership

This file owns the initial estimate rule and qualification boundary within solvers. The pinned owner design declares `src/solvers/initial_estimate.rs` at line 827.

# Does not own

This file does not own source publication, business decisions, authority changes, authoritative accounting recognition or transaction posting.

# Invariants

Record optional numeric seed, not authoritative truth or a sole root guarantee. Preserve pure typed inputs, scope, method and precision. Calculation results are not business authorization, settled outcomes, recognized values or posting evidence. Use explicit 0.05 initial estimate as search metadata rather than a qualified solution. A result may disagree with estimate but must preserve diagnostic provenance.

# Integration

~~~text
Explicitly scoped synthetic inputs and declared method edition
   ↓
Initial estimate in financial math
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

**Proposed; NotRun.** Use explicit 0.05 initial estimate as search metadata rather than a qualified solution. A result may disagree with estimate but must preserve diagnostic provenance.
