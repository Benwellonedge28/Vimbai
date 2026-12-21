<!-- Distributed sampling in statistics; planned design only, no implementation claimed. -->

# Ownership

This file owns the distributed sampling rule and evidence boundary in distributed. The pinned owner design declares `src/distributed/distributed_sampling.rs` at line 1413.

# Does not own

This file does not own financial decisions, external integration, authoritative accounting recognition or transaction posting.

# Invariants

Use stable nonsecurity stream assignments and eligibility. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result. For synthetic strata A and B with four IDs each, preserve two distinct IDs per stratum and record method and seed; duplicated IDs cannot be counted as coverage.

# Integration

~~~text
Caller-supplied synthetic quantities, method revision and cut
   ↓
Distributed sampling in statistics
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

**Proposed; NotRun.** For synthetic strata A and B with four IDs each, preserve two distinct IDs per stratum and record method and seed; duplicated IDs cannot be counted as coverage.
