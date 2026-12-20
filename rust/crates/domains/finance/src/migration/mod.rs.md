<!-- Src Migration module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named migration module interfaces, including `historical_assumptions.rs`, `legacy_appraisals.rs`, `legacy_calculation_results.rs`, `legacy_debt_records.rs`, `legacy_financial_goals.rs`, `legacy_financial_records.rs`, `legacy_income_sources.rs`, `legacy_investment_records.rs`, `legacy_recurring_items.rs`, `legacy_tax_bands.rs`, `legacy_trade_finance.rs`, `migration_evidence.rs`, `validation.rs`. The pinned owner design declares `src/migration/mod.rs` at line 2057.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Scoped original identity governs restore and retry; an older replica cannot replace observed inputs, resume a rejected write, or inherit authorization. Expose only the mapped local interfaces: `historical_assumptions.rs`, `legacy_appraisals.rs`, `legacy_calculation_results.rs`, `legacy_debt_records.rs`, `legacy_financial_goals.rs`, `legacy_financial_records.rs`, `legacy_income_sources.rs`, `legacy_investment_records.rs`, `legacy_recurring_items.rs`, `legacy_tax_bands.rs`, `legacy_trade_finance.rs`, `migration_evidence.rs`, `validation.rs`. Importing the module makes no provider call and records no financial effect. Expose each previously verified child interface only in its declared role: `historical_assumptions.rs`, `legacy_appraisals.rs`, `legacy_calculation_results.rs`, `legacy_debt_records.rs`, `legacy_financial_goals.rs`, `legacy_financial_records.rs`, `legacy_income_sources.rs`, `legacy_investment_records.rs`, `legacy_recurring_items.rs`, `legacy_tax_bands.rs`, `legacy_trade_finance.rs`, `migration_evidence.rs`, `validation.rs`. Importing the group dispatches no work.

# Integration

~~~text
versioned source and durable operation checkpoints
   ↓
Src Migration module boundary
   ↓
safe replay and migration owners
~~~

# Scalability

No semantic limit is imposed on eligible migration module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeMismatch`, `CommitUnknown`, `StaleWriter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_id`, `original_operation_id`, `writer_epoch`, `scope_ref`, `resume_cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Lose acknowledgement after a durable plan revision; resuming by operation ID returns the saved revision without adding a duplicate. In a synthetic composition fixture, import each previously qualified child (`historical_assumptions.rs`, `legacy_appraisals.rs`, `legacy_calculation_results.rs`, `legacy_debt_records.rs`, `legacy_financial_goals.rs`, `legacy_financial_records.rs`, `legacy_income_sources.rs`, `legacy_investment_records.rs`, `legacy_recurring_items.rs`, `legacy_tax_bands.rs`, `legacy_trade_finance.rs`, `migration_evidence.rs`, `validation.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
