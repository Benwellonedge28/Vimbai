<!-- Declining balance arithmetic in financial math; planned design only, no implementation claimed. -->

# Ownership

This file owns the declining balance arithmetic rule and evidence boundary in depreciation math. The pinned owner design declares `src/depreciation_math/declining_balance_arithmetic.rs` at line 800.

# Does not own

This file does not own financial decisions, external integration, authoritative accounting recognition or transaction posting.

# Invariants

Apply approved period basis and avoid crossing stated residual. Preserve pure typed inputs, scope, method and precision. Calculation results are not business authorization, settled outcomes, recognized values or posting evidence. 100 carrying at 20% yields charge 20, but declared residual 90 caps it at 10.

# Integration

~~~text
Caller-supplied synthetic quantities, method revision and cut
   ↓
Declining balance arithmetic in financial math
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

**Proposed; NotRun.** 100 carrying at 20% yields charge 20, but declared residual 90 caps it at 10.
