<!-- Capital weight in financial math; planned design only, no implementation claimed. -->

# Ownership

This file owns the capital weight rule and evidence boundary in capital cost math. The pinned owner design declares `src/capital_cost_math/capital_weight.rs` at line 761.

# Does not own

This file does not own financial decisions, external integration, authoritative accounting recognition or transaction posting.

# Invariants

Use exact consistent value basis and nonzero qualified denominator. Preserve pure typed inputs, scope, method and precision. Calculation results are not business authorization, settled outcomes, recognized values or posting evidence. Debt 40 and equity 60 on same basis give weights .4 and .6; zero total or mixed unnormalised currency unqualified.

# Integration

~~~text
Caller-supplied synthetic quantities, method revision and cut
   ↓
Capital weight in financial math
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

**Proposed; NotRun.** Debt 40 and equity 60 on same basis give weights .4 and .6; zero total or mixed unnormalised currency unqualified.
