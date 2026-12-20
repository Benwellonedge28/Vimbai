<!-- Calculation engine in financial math; planned design only, no implementation claimed. -->

# Ownership

This file owns the calculation engine rule and qualification boundary within execution. The pinned owner design declares `src/execution/calculation_engine.rs` at line 855.

# Does not own

This file does not own source publication, business decisions, authority changes, authoritative accounting recognition or transaction posting.

# Invariants

Run pure safe financial math with no networking or ledger actions. Preserve pure typed inputs, scope, method and precision. Calculation results are not business authorization, settled outcomes, recognized values or posting evidence. Batch with two accepted local calculations and one unsupported method reports two results and one typed refusal, never three successes.

# Integration

~~~text
Explicitly scoped synthetic inputs and declared method edition
   ↓
Calculation engine in financial math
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

**Proposed; NotRun.** Batch with two accepted local calculations and one unsupported method reports two results and one typed refusal, never three successes.
