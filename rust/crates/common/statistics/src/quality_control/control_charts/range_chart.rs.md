<!-- Range chart in statistics; planned design only, no implementation claimed. -->

# Ownership

This file owns the range chart rule and evidence boundary in quality control. The pinned owner design declares `src/quality_control/control_charts/range_chart.rs` at line 1274.

# Does not own

This file does not own financial decisions, external integration, authoritative accounting recognition or transaction posting.

# Invariants

Use eligible subgroup size and range basis. Attach units, purpose, scope, method and data edition. Never convert statistically incomplete coverage into a factual result. Known subgroups [2,2,2] and [2,4,8] give ranges 0 and 6; an empty subgroup must not pass as a measured zero range.

# Integration

~~~text
Caller-supplied synthetic quantities, method revision and cut
   ↓
Range chart in statistics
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

**Proposed; NotRun.** Known subgroups [2,2,2] and [2,4,8] give ranges 0 and 6; an empty subgroup must not pass as a measured zero range.
