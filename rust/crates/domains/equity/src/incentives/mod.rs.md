<!-- Src Incentives interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `accounting_binding.rs`, `dilution_effect.rs`, `entitlement.rs`, `exercise.rs`, `expiry.rs`, `forfeiture.rs`, `grant.rs`, `plan_reference.rs`, `settlement_binding.rs`, `vested_interest.rs`, `vesting_terms.rs`. The pinned owner design declares `src/incentives/mod.rs` at line 1000.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Declare, allocate, approve, settle and post separately. Approved reserve classification does not prove available cash and computed payout is not a payment instruction. Expose the mapped local interfaces: `accounting_binding.rs`, `dilution_effect.rs`, `entitlement.rs`, `exercise.rs`, `expiry.rs`, `forfeiture.rs`, `grant.rs`, `plan_reference.rs`, `settlement_binding.rs`, `vested_interest.rs`, `vesting_terms.rs`. Importing the module commits nothing and changes no authority. Verify the declared composition of these previously qualified child contracts: `accounting_binding.rs`, `dilution_effect.rs`, `entitlement.rs`, `exercise.rs`, `expiry.rs`, `forfeiture.rs`, `grant.rs`, `plan_reference.rs`, `settlement_binding.rs`, `vested_interest.rs`, `vesting_terms.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved distribution decision and independent supporting balances
   ↓
Src Incentives interface composition
   ↓
classification and settlement reconciliation
~~~

# Scalability

No semantic limit is imposed on eligible incentives module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SettlementUnverified`, `ReserveBasisMissing`, `DistributionBlocked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `distribution_id`, `approval_edition`, `entitlement_cutoff`, `exact_money`, `settlement_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Legacy paid status for USD100 with USD60 verified leaves USD40 unsettled; no separate posting is inferred from a journal-text field. For this module, compare closure over `accounting_binding.rs`, `dilution_effect.rs`, `entitlement.rs`, `exercise.rs`, `expiry.rs`, `forfeiture.rs`, `grant.rs`, `plan_reference.rs`, `settlement_binding.rs`, `vested_interest.rs`, `vesting_terms.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
