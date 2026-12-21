<!-- Src Reserves Other Equity Components composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src reserves other equity components module surface and declared child composition, including `hedging_binding.rs`, `oci_binding.rs`, `revaluation_binding.rs`, `translation_binding.rs`. The pinned owner design declares `src/reserves/other_equity_components/mod.rs` at line 762.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Declare, allocate, approve, settle and post separately. Approved reserve classification does not prove available cash and computed payout is not a payment instruction. Expose the mapped local interfaces: `hedging_binding.rs`, `oci_binding.rs`, `revaluation_binding.rs`, `translation_binding.rs`. Importing the module commits nothing and changes no authority. Keep the previously verified interfaces `hedging_binding.rs`, `oci_binding.rs`, `revaluation_binding.rs`, `translation_binding.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
approved distribution decision and independent supporting balances
   ↓
Src Reserves Other Equity Components composition boundary
   ↓
classification and settlement reconciliation
~~~

# Scalability

No semantic limit is imposed on eligible reserves / other equity components module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SettlementUnverified`, `ReserveBasisMissing`, `DistributionBlocked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `distribution_id`, `approval_edition`, `entitlement_cutoff`, `exact_money`, `settlement_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Legacy paid status for USD100 with USD60 verified leaves USD40 unsettled; no separate posting is inferred from a journal-text field. Exercise the composition with the verified neighboring interfaces `hedging_binding.rs`, `oci_binding.rs`, `revaluation_binding.rs`, `translation_binding.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
