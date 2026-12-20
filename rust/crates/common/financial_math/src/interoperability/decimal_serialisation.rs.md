<!-- Decimal serialisation in financial math; planned design only, no implementation claimed. -->

# Ownership

This file owns the decimal serialisation rule and evidence boundary in interoperability. The pinned owner design declares `src/interoperability/decimal_serialisation.rs` at line 931.

# Does not own

This file does not own financial decisions, external integration, authoritative accounting recognition or transaction posting.

# Invariants

Use canonical exact decimal text at qualified boundary, never cast through binary float. Preserve pure typed inputs, scope, method and precision. Calculation results are not business authorization, settled outcomes, recognized values or posting evidence. 123456789012345678901.550001 round-trips exactly; missing, zero and losing conversion not merged.

# Integration

~~~text
Caller-supplied synthetic quantities, method revision and cut
   ↓
Decimal serialisation in financial math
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

**Proposed; NotRun.** 123456789012345678901.550001 round-trips exactly; missing, zero and losing conversion not merged.
