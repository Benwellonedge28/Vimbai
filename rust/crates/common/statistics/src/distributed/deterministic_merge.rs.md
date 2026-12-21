<!-- Deterministic merge in statistics; planned design only, no implementation claimed. -->

# Ownership

This file owns the deterministic merge rule and evidence boundary in distributed. The pinned owner design declares `src/distributed/deterministic_merge.rs` at line 1408.

# Does not own

This file does not own financial decisions, external integration, authoritative accounting recognition or transaction posting.

# Invariants

Pin reduction order and numerical equivalence tolerance. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result. Benign unit count partitions A=5 B=7 C=0 emit count 12 with distinct ordered refs independent of arrival; missing C is incomplete not observed zero.

# Integration

~~~text
Caller-supplied synthetic quantities, method revision and cut
   ↓
Deterministic merge in statistics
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

**Proposed; NotRun.** Benign unit count partitions A=5 B=7 C=0 emit count 12 with distinct ordered refs independent of arrival; missing C is incomplete not observed zero.
