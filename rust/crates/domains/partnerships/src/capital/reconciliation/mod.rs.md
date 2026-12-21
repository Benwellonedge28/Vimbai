<!-- Src Capital Reconciliation module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named reconciliation module interfaces, including `capital_position_binding.rs`, `contribution_reconciliation.rs`, `partner_balance_reconciliation.rs`, `reconciliation_evidence.rs`. The pinned owner design declares `src/capital/reconciliation/mod.rs` at line 771.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Booked capital, a promise, a drawing and a repayable loan must have distinct kinds and reconciliation paths; retirement does not collapse their balances. Expose the mapped local interfaces: `capital_position_binding.rs`, `contribution_reconciliation.rs`, `partner_balance_reconciliation.rs`, `reconciliation_evidence.rs`. Merely importing the module performs no persistence, notification or payment. Expose each previously verified child interface only in its declared role: `capital_position_binding.rs`, `contribution_reconciliation.rs`, `partner_balance_reconciliation.rs`, `reconciliation_evidence.rs`. Importing the group dispatches no work.

# Integration

~~~text
scoped partner commitment and verified contribution or drawing
   ↓
Src Capital Reconciliation module boundary
   ↓
partner capital reconciliation
~~~

# Scalability

No semantic limit is imposed on eligible capital / reconciliation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ContributionUnverified`, `CapitalMethodMismatch`, `UnknownBalance`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `partner_id`, `capital_method`, `commitment_ref`, `actual_effect_ref`, `exact_money`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. USD100 committed and USD60 received remain USD100 committed, USD60 proven and USD40 outstanding; a separate USD20 partner loan does not increase capital. In a synthetic composition fixture, import each previously qualified child (`capital_position_binding.rs`, `contribution_reconciliation.rs`, `partner_balance_reconciliation.rs`, `reconciliation_evidence.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
