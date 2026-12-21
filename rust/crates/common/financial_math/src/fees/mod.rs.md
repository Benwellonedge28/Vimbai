<!-- Src Fees interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `exclusive_fee.rs`, `fee_allocation.rs`, `fee_validation.rs`, `fixed_fee.rs`, `inclusive_fee.rs`, `maximum_fee.rs`, `minimum_fee.rs`, `proportional_fee.rs`, `recurring_fee.rs`, `tiered_fee.rs`. The pinned owner design declares `src/fees/mod.rs` at line 765.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `exclusive_fee`, `fee_allocation`, `fee_validation`, `fixed_fee`, `inclusive_fee`, `maximum_fee`, `minimum_fee`, `proportional_fee`, `recurring_fee`, `tiered_fee`. Resolve individual prerequisite evidence before qualified interpretation. Preserve pure typed inputs, scope, method and precision. Calculation results are not business authorization, settled outcomes, recognized values or posting evidence. Verify the declared composition of these previously qualified child contracts: `exclusive_fee.rs`, `fee_allocation.rs`, `fee_validation.rs`, `fixed_fee.rs`, `inclusive_fee.rs`, `maximum_fee.rs`, `minimum_fee.rs`, `proportional_fee.rs`, `recurring_fee.rs`, `tiered_fee.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Approved amounts and explicit fee terms
   ↓
Src Fees interface composition
   ↓
Pure fee calculation
~~~

# Scalability

No semantic limit is imposed on valid fees records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by explicit owner rounding policy and stable per-line key. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use exact compatible allocations; show residual and do not hide insufficient inputs.

# Errors

Use typed IneligibleWeight / IncompatibleUnit / Infeasible / ResidualUnallocated outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `fee_ref`, `qualified_base`, `rate`, `round_policy`, `result`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Allocation and rounding conservation (NotRun). Distribute USD100.00 by explicit equal weights over IDs A, B and C at cent precision. With chosen largest remainder and stable A-first tie-break, outputs USD33.34, USD33.33 and USD33.33 sum to exactly USD100.00. Changing input order cannot change tie result. Keep no-coverage weights typed missing and no silent equal allocation for unsupported drivers. For this module, compare closure over `exclusive_fee.rs`, `fee_allocation.rs`, `fee_validation.rs`, `fixed_fee.rs`, `inclusive_fee.rs`, `maximum_fee.rs`, `minimum_fee.rs`, `proportional_fee.rs`, `recurring_fee.rs`, `tiered_fee.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
