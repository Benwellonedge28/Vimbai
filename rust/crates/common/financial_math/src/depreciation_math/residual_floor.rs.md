<!-- Residual floor in financial math; planned design only, no implementation claimed. -->

# Ownership

This file owns the residual floor rule and evidence boundary in depreciation math. The pinned owner design declares `src/depreciation_math/residual_floor.rs` at line 803.

# Does not own

This file does not own financial decisions, external integration, authoritative accounting recognition or transaction posting.

# Invariants

Require agreed residual basis; floor is not disposal or ownership status. Preserve pure typed inputs, scope, method and precision. Calculation results are not business authorization, settled outcomes, recognized values or posting evidence. Carrying 103 residual 100 proposed charge 5 caps at 3; already below floor never invents reversal.

# Integration

~~~text
Caller-supplied synthetic quantities, method revision and cut
   ↓
Residual floor in financial math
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

**Proposed; NotRun.** Carrying 103 residual 100 proposed charge 5 caps at 3; already below floor never invents reversal.
