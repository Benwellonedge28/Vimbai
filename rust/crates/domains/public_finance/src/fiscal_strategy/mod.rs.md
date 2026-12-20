<!-- Src Fiscal Strategy interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `debt_objectives.rs`, `expenditure_objectives.rs`, `fiscal_adjustment_strategy.rs`, `fiscal_balance_objectives.rs`, `fiscal_consolidation_strategy.rs`, `fiscal_objectives.rs`, `fiscal_stimulus_scenario.rs`, `fiscal_strategy.rs`, `public_investment_priorities.rs`, `revenue_objectives.rs`, `strategy_approval.rs`, `strategy_revision.rs`, `verification.rs`. The pinned owner design declares `src/fiscal_strategy/mod.rs` at line 843.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Ceilings and escape clauses require approved instruments, version and scope. An exception is not blanket authority, expires when specified and cannot approve external payments or waive unrelated controls. Keep stock, flow and ratio criteria separate. Expose these declared child interfaces: `debt_objectives.rs`, `expenditure_objectives.rs`, `fiscal_adjustment_strategy.rs`, `fiscal_balance_objectives.rs`, `fiscal_consolidation_strategy.rs`, `fiscal_objectives.rs`, `fiscal_stimulus_scenario.rs`, `fiscal_strategy.rs`, `public_investment_priorities.rs`, `revenue_objectives.rs`, `strategy_approval.rs`, `strategy_revision.rs`, `verification.rs`. Importing them does not grant fiscal authority or perform an effect. Verify the declared composition of these previously qualified child contracts: `debt_objectives.rs`, `expenditure_objectives.rs`, `fiscal_adjustment_strategy.rs`, `fiscal_balance_objectives.rs`, `fiscal_consolidation_strategy.rs`, `fiscal_objectives.rs`, `fiscal_stimulus_scenario.rs`, `fiscal_strategy.rs`, `public_investment_priorities.rs`, `revenue_objectives.rs`, `strategy_approval.rs`, `strategy_revision.rs`, `verification.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
authorized fiscal instruments and policy inputs
   ↓
Src Fiscal Strategy interface composition
   ↓
independent authority and compliance decisions
~~~

# Scalability

No semantic limit is imposed on eligible fiscal strategy module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `RuleUnavailable`, `ExceptionExpired`, `ConstraintViolation`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `RuleId`, `RuleRevision`, `InstrumentRef`, `EffectivePeriod`, `LimitBasis`, `ExceptionId`, `ApprovalReceipt`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. An emergency instrument allows a specific purpose until a fixture deadline. Same amount under another purpose or after that deadline is rejected, while preserved earlier evidence remains verifiable. For this module, compare closure over `debt_objectives.rs`, `expenditure_objectives.rs`, `fiscal_adjustment_strategy.rs`, `fiscal_balance_objectives.rs`, `fiscal_consolidation_strategy.rs`, `fiscal_objectives.rs`, `fiscal_stimulus_scenario.rs`, `fiscal_strategy.rs`, `public_investment_priorities.rs`, `revenue_objectives.rs`, `strategy_approval.rs`, `strategy_revision.rs`, `verification.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
