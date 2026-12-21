<!-- Src Distributions Allocation module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named allocation module interfaces, including `class_priority.rs`, `fractional_residual.rs`, `participation.rs`, `per_share.rs`, `proportional.rs`, `reconciliation.rs`. The pinned owner design declares `src/distributions/allocation/mod.rs` at line 846.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Declare, allocate, approve, settle and post separately. Approved reserve classification does not prove available cash and computed payout is not a payment instruction. Expose the mapped local interfaces: `class_priority.rs`, `fractional_residual.rs`, `participation.rs`, `per_share.rs`, `proportional.rs`, `reconciliation.rs`. Importing the module commits nothing and changes no authority. Expose each previously verified child interface only in its declared role: `class_priority.rs`, `fractional_residual.rs`, `participation.rs`, `per_share.rs`, `proportional.rs`, `reconciliation.rs`. Importing the group dispatches no work.

# Integration

~~~text
approved distribution decision and independent supporting balances
   ↓
Src Distributions Allocation module boundary
   ↓
classification and settlement reconciliation
~~~

# Scalability

No semantic limit is imposed on eligible distributions / allocation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SettlementUnverified`, `ReserveBasisMissing`, `DistributionBlocked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `distribution_id`, `approval_edition`, `entitlement_cutoff`, `exact_money`, `settlement_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Legacy paid status for USD100 with USD60 verified leaves USD40 unsettled; no separate posting is inferred from a journal-text field. In a synthetic composition fixture, import each previously qualified child (`class_priority.rs`, `fractional_residual.rs`, `participation.rs`, `per_share.rs`, `proportional.rs`, `reconciliation.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
