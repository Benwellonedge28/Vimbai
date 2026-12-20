<!-- Src Pledges interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `conditional_pledge.rs`, `matching_pledge.rs`, `missed_pledge.rs`, `partial_fulfilment.rs`, `pledge.rs`, `pledge_cancellation.rs`, `pledge_condition.rs`, `pledge_confirmation.rs`, `pledge_expiry.rs`, `pledge_fulfilment.rs`, `pledge_registry.rs`, `pledge_schedule.rs`, `pledge_status.rs`, `recognition_binding.rs`, `recurring_pledge.rs`, `scheduler_binding.rs`. The pinned owner design declares `src/pledges/mod.rs` at line 808.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Due pledge is intent, not receipt. In-kind possession, valuation and accounting recognition remain separate; receipt correction preserves original identity. Expose the mapped local interfaces: `conditional_pledge.rs`, `matching_pledge.rs`, `missed_pledge.rs`, `partial_fulfilment.rs`, `pledge.rs`, `pledge_cancellation.rs`, `pledge_condition.rs`, `pledge_confirmation.rs`, `pledge_expiry.rs`, `pledge_fulfilment.rs`, `pledge_registry.rs`, `pledge_schedule.rs`, `pledge_status.rs`, `recognition_binding.rs`, `recurring_pledge.rs`, `scheduler_binding.rs`. Merely importing the module performs no persistence, notification or payment. Verify the declared composition of these previously qualified child contracts: `conditional_pledge.rs`, `matching_pledge.rs`, `missed_pledge.rs`, `partial_fulfilment.rs`, `pledge.rs`, `pledge_cancellation.rs`, `pledge_condition.rs`, `pledge_confirmation.rs`, `pledge_expiry.rs`, `pledge_fulfilment.rs`, `pledge_registry.rs`, `pledge_schedule.rs`, `pledge_status.rs`, `recognition_binding.rs`, `recurring_pledge.rs`, `scheduler_binding.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
donor intent and independently confirmed money or goods
   ↓
Src Pledges interface composition
   ↓
fund allocation, receipt review and Accounting intake
~~~

# Scalability

No semantic limit is imposed on eligible pledges module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ReceiptUnverified`, `ValuationMissing`, `DonorBindingMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `pledge_id`, `donation_ref`, `verified_receipt_ref`, `restriction_edition`, `valuation_basis`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A USD100 pledge becomes due with no receipt; qualified route issues nothing. USD30 confirmed produces at most one receipt for USD30 and keeps USD70 open. For this module, compare closure over `conditional_pledge.rs`, `matching_pledge.rs`, `missed_pledge.rs`, `partial_fulfilment.rs`, `pledge.rs`, `pledge_cancellation.rs`, `pledge_condition.rs`, `pledge_confirmation.rs`, `pledge_expiry.rs`, `pledge_fulfilment.rs`, `pledge_registry.rs`, `pledge_schedule.rs`, `pledge_status.rs`, `recognition_binding.rs`, `recurring_pledge.rs`, `scheduler_binding.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
