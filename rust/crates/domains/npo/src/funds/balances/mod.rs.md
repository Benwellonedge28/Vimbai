<!-- Src Funds Balances module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named balances module interfaces, including `available_balance.rs`, `balance_reconciliation.rs`, `committed_balance.rs`, `committed_expenditure.rs`, `opening_balance_binding.rs`, `pending_amount.rs`, `reserved_amount.rs`, `restricted_balance.rs`. The pinned owner design declares `src/funds/balances/mod.rs` at line 517.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Carry purpose, interval and available amount separately; eligibility, reservation, disbursement and release require independent proof. Never merge designated with donor-restricted funds. Expose the mapped local interfaces: `available_balance.rs`, `balance_reconciliation.rs`, `committed_balance.rs`, `committed_expenditure.rs`, `opening_balance_binding.rs`, `pending_amount.rs`, `reserved_amount.rs`, `restricted_balance.rs`. Merely importing the module performs no persistence, notification or payment. Expose each previously verified child interface only in its declared role: `available_balance.rs`, `balance_reconciliation.rs`, `committed_balance.rs`, `committed_expenditure.rs`, `opening_balance_binding.rs`, `pending_amount.rs`, `reserved_amount.rs`, `restricted_balance.rs`. Importing the group dispatches no work.

# Integration

~~~text
approved grant terms, fund policy and verified records
   ↓
Src Funds Balances module boundary
   ↓
grant stewardship and restricted budget reconciliation
~~~

# Scalability

No semantic limit is imposed on eligible funds / balances module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PurposeMismatch`, `RestrictionReleaseUnverified`, `InsufficientEligibleBalance`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `fund_id`, `restriction_edition`, `grant_ref`, `commitment_id`, `exact_money`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. USD100 verified restricted to programme A; USD70 committed leaves USD30 eligible. Concurrent independent USD40 request cannot be fully accepted; programme B sees none available. In a synthetic composition fixture, import each previously qualified child (`available_balance.rs`, `balance_reconciliation.rs`, `committed_balance.rs`, `committed_expenditure.rs`, `opening_balance_binding.rs`, `pending_amount.rs`, `reserved_amount.rs`, `restricted_balance.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
