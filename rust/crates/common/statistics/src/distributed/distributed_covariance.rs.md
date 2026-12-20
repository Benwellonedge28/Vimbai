<!-- Distributed covariance in statistics; planned design only, no implementation claimed. -->

# Ownership

This file owns the distributed covariance rule and evidence boundary in distributed. The pinned owner design declares `src/distributed/distributed_covariance.rs` at line 1411.

# Does not own

This file does not own financial decisions, external integration, authoritative accounting recognition or transaction posting.

# Invariants

Merge eligible sufficient statistics with matching measure and weighting. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result. Disjoint paired observations (1,2),(2,4) and (3,6) give population covariance 4/3, matching batch; overlapping IDs are not counted twice.

# Integration

~~~text
Caller-supplied synthetic quantities, method revision and cut
   ↓
Distributed covariance in statistics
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

**Proposed; NotRun.** Disjoint paired observations (1,2),(2,4) and (3,6) give population covariance 4/3, matching batch; overlapping IDs are not counted twice.
