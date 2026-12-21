<!-- Src Donations Allocation module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named allocation module interfaces, including `allocation_snapshot.rs`, `allocation_validation.rs`, `donor_designation.rs`, `fund_allocation.rs`, `programme_allocation.rs`, `split_allocation.rs`. The pinned owner design declares `src/donations/allocation/mod.rs` at line 698.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Due pledge is intent, not receipt. In-kind possession, valuation and accounting recognition remain separate; receipt correction preserves original identity. Expose the mapped local interfaces: `allocation_snapshot.rs`, `allocation_validation.rs`, `donor_designation.rs`, `fund_allocation.rs`, `programme_allocation.rs`, `split_allocation.rs`. Merely importing the module performs no persistence, notification or payment. Expose each previously verified child interface only in its declared role: `allocation_snapshot.rs`, `allocation_validation.rs`, `donor_designation.rs`, `fund_allocation.rs`, `programme_allocation.rs`, `split_allocation.rs`. Importing the group dispatches no work.

# Integration

~~~text
donor intent and independently confirmed money or goods
   ↓
Src Donations Allocation module boundary
   ↓
fund allocation, receipt review and Accounting intake
~~~

# Scalability

No semantic limit is imposed on eligible donations / allocation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ReceiptUnverified`, `ValuationMissing`, `DonorBindingMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `pledge_id`, `donation_ref`, `verified_receipt_ref`, `restriction_edition`, `valuation_basis`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A USD100 pledge becomes due with no receipt; qualified route issues nothing. USD30 confirmed produces at most one receipt for USD30 and keeps USD70 open. In a synthetic composition fixture, import each previously qualified child (`allocation_snapshot.rs`, `allocation_validation.rs`, `donor_designation.rs`, `fund_allocation.rs`, `programme_allocation.rs`, `split_allocation.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
