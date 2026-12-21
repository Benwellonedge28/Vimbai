<!-- Src Owner Capital interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `additional_capital.rs`, `capital_account_binding.rs`, `capital_withdrawal.rs`, `closing_capital.rs`, `drawings.rs`, `non_cash_drawings.rs`, `opening_capital.rs`, `ownership_adjustment.rs`, `profit_allocation_binding.rs`, `reconciliation.rs`. The pinned owner design declares `src/owner_capital/mod.rs` at line 889.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Authorized amount, register movement, cash receipt and journal posting are separate. Apply original scoped operation once, with exact units and no implicit shares from money alone. Expose the mapped local interfaces: `additional_capital.rs`, `capital_account_binding.rs`, `capital_withdrawal.rs`, `closing_capital.rs`, `drawings.rs`, `non_cash_drawings.rs`, `opening_capital.rs`, `ownership_adjustment.rs`, `profit_allocation_binding.rs`, `reconciliation.rs`. Importing the module commits nothing and changes no authority. Verify the declared composition of these previously qualified child contracts: `additional_capital.rs`, `capital_account_binding.rs`, `capital_withdrawal.rs`, `closing_capital.rs`, `drawings.rs`, `non_cash_drawings.rs`, `opening_capital.rs`, `ownership_adjustment.rs`, `profit_allocation_binding.rs`, `reconciliation.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
authorized register action and independently qualified receipts
   ↓
Src Owner Capital interface composition
   ↓
share reconciliation and Accounting intake
~~~

# Scalability

No semantic limit is imposed on eligible owner capital module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `QuantityMismatch`, `ConsiderationUnverified`, `DuplicateConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `instrument_id`, `action_id`, `register_revision`, `quantity`, `cash_evidence_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. 100 shares authorized and 60 issued with confirmed register receipt leaves 40 unissued. Missing cash receipt remains unresolved; replay cannot increase share count. For this module, compare closure over `additional_capital.rs`, `capital_account_binding.rs`, `capital_withdrawal.rs`, `closing_capital.rs`, `drawings.rs`, `non_cash_drawings.rs`, `opening_capital.rs`, `ownership_adjustment.rs`, `profit_allocation_binding.rs`, `reconciliation.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
