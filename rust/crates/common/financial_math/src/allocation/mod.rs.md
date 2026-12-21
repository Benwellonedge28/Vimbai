<!-- Src Allocation module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named allocation module interfaces, including `allocation_reconciliation.rs`, `allocation_validation.rs`, `constrained_allocation.rs`, `equal_allocation.rs`, `largest_remainder.rs`, `proportional_allocation.rs`, `remainder_allocation.rs`, `weighted_allocation.rs`. The pinned owner design declares `src/allocation/mod.rs` at line 730.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `allocation_reconciliation`, `allocation_validation`, `constrained_allocation`, `equal_allocation`, `largest_remainder`, `proportional_allocation`, `remainder_allocation`, `weighted_allocation`. Resolve individual prerequisite evidence before qualified interpretation. Preserve pure typed inputs, scope, method and precision. Calculation results are not business authorization, settled outcomes, recognized values or posting evidence. Expose each previously verified child interface only in its declared role: `allocation_reconciliation.rs`, `allocation_validation.rs`, `constrained_allocation.rs`, `equal_allocation.rs`, `largest_remainder.rs`, `proportional_allocation.rs`, `remainder_allocation.rs`, `weighted_allocation.rs`. Importing the group dispatches no work.

# Integration

~~~text
Qualified totals, weights and approved precision
   ↓
Src Allocation module boundary
   ↓
Pure monetary allocation results
~~~

# Scalability

No semantic limit is imposed on valid allocation records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by explicit owner rounding policy and stable per-line key. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use exact compatible allocations; show residual and do not hide insufficient inputs.

# Errors

Use typed IneligibleWeight / IncompatibleUnit / Infeasible / ResidualUnallocated outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `total`, `items`, `weights`, `allowed_increment`, `residual`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Allocation and rounding conservation (NotRun). Distribute USD100.00 by explicit equal weights over IDs A, B and C at cent precision. With chosen largest remainder and stable A-first tie-break, outputs USD33.34, USD33.33 and USD33.33 sum to exactly USD100.00. Changing input order cannot change tie result. Keep no-coverage weights typed missing and no silent equal allocation for unsupported drivers. In a synthetic composition fixture, import each previously qualified child (`allocation_reconciliation.rs`, `allocation_validation.rs`, `constrained_allocation.rs`, `equal_allocation.rs`, `largest_remainder.rs`, `proportional_allocation.rs`, `remainder_allocation.rs`, `weighted_allocation.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
