<!-- Level perpetuity in financial math; planned design only, no implementation claimed. -->

# Ownership

This file owns the level perpetuity rule and qualification boundary within perpetuities. The pinned owner design declares `src/perpetuities/level_perpetuity.rs` at line 567.

# Does not own

This file does not own source publication, business decisions, authority changes, authoritative accounting recognition or transaction posting.

# Invariants

Require qualifying positive discount denominator and eligible fixed amount. Preserve pure typed inputs, scope, method and precision. Calculation results are not business authorization, settled outcomes, recognized values or posting evidence. Ordinary perpetual payment 10 at 10% has value 100 when first payment is next period. Zero discount yields no qualified finite output.

# Integration

~~~text
Explicitly scoped synthetic inputs and declared method edition
   ↓
Level perpetuity in financial math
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

**Proposed; NotRun.** Ordinary perpetual payment 10 at 10% has value 100 when first payment is next period. Zero discount yields no qualified finite output.
