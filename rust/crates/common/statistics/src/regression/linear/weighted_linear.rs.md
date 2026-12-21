<!-- Weighted linear in statistics; planned design only, no implementation claimed. -->

# Ownership

This file owns the weighted linear rule and evidence boundary in regression. The pinned owner design declares `src/regression/linear/weighted_linear.rs` at line 844.

# Does not own

This file does not own financial decisions, external integration, authoritative accounting recognition or transaction posting.

# Invariants

Declare eligible weighting and report rank/df. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result. Exact-fit points from shop series y=1+2x remain on that line with positive weights; negative weights are rejected rather than treated as absolute.

# Integration

~~~text
Caller-supplied synthetic quantities, method revision and cut
   ↓
Weighted linear in statistics
   ↓
Qualified local calculation result and its diagnostic record
~~~

# Scalability

No fixed domain count is introduced; bound working precision, memory and partial processing while preserving declared numeric policy.

# Determinism

Freeze method version, exact typed inputs and declared ordering or rounding before calculation; replay under historical edition explicitly.

# Resource safety

Use only safe Rust and checked numeric operations; inaccessible working precision or unsupported assumptions do not become a qualified result.

# Errors

Preserve separate InvalidInput, MissingBasis, CapacityExceeded and Incomplete outcomes instead of numeric defaults.

# Serialization

Carry exact numeric encoding and units, method edition, basis, result state and source input reference; numeric outputs do not carry authority.

# Testing

**Proposed; NotRun.** Exact-fit points from shop series y=1+2x remain on that line with positive weights; negative weights are rejected rather than treated as absolute.
