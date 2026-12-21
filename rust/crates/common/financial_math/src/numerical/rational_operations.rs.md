<!-- Rational operations in financial math; planned design only, no implementation claimed. -->

# Ownership

This file owns the rational operations rule and evidence boundary in numerical. The pinned owner design declares `src/numerical/rational_operations.rs` at line 842.

# Does not own

This file does not own financial decisions, external integration, authoritative accounting recognition or transaction posting.

# Invariants

Maintain dimension and exact reduced fraction where supported, exposing denominator zero. Preserve pure typed inputs, scope, method and precision. Calculation results are not business authorization, settled outcomes, recognized values or posting evidence. 1/3 + 1/6 = reduced 1/2; zero denominator rejected.

# Integration

~~~text
Caller-supplied synthetic quantities, method revision and cut
   ↓
Rational operations in financial math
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

**Proposed; NotRun.** 1/3 + 1/6 = reduced 1/2; zero denominator rejected.
