<!-- Src Fiscal Aggregates interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `aggregate_context.rs`, `aggregate_definition.rs`, `aggregate_revision.rs`, `cash_surplus_deficit.rs`, `expenditure_aggregate.rs`, `expense_aggregate.rs`, `financing_requirement.rs`, `gross_debt_reference.rs`, `net_debt_reference.rs`, `net_financial_worth.rs`, `net_lending_borrowing.rs`, `operating_balance.rs`, `overall_balance.rs`, `primary_balance.rs`, `public_sector_net_worth.rs`, `revenue_aggregate.rs`. The pinned owner design declares `src/fiscal_aggregates/mod.rs` at line 2578.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Map scopes, exact currencies and institutional boundary explicitly. Statistical bridge or elimination is a report adjustment, not a source ledger mutation. Reconcile qualified originals and paired references, not totals alone; publish unresolved residual and basis. Expose these declared child interfaces: `aggregate_context.rs`, `aggregate_definition.rs`, `aggregate_revision.rs`, `cash_surplus_deficit.rs`, `expenditure_aggregate.rs`, `expense_aggregate.rs`, `financing_requirement.rs`, `gross_debt_reference.rs`, `net_debt_reference.rs`, `net_financial_worth.rs`, `net_lending_borrowing.rs`, `operating_balance.rs`, `overall_balance.rs`, `primary_balance.rs`, `public_sector_net_worth.rs`, `revenue_aggregate.rs`, `verification.rs`. Importing them does not grant fiscal authority or perform an effect. Verify the declared composition of these previously qualified child contracts: `aggregate_context.rs`, `aggregate_definition.rs`, `aggregate_revision.rs`, `cash_surplus_deficit.rs`, `expenditure_aggregate.rs`, `expense_aggregate.rs`, `financing_requirement.rs`, `gross_debt_reference.rs`, `net_debt_reference.rs`, `net_financial_worth.rs`, `net_lending_borrowing.rs`, `operating_balance.rs`, `overall_balance.rs`, `primary_balance.rs`, `public_sector_net_worth.rs`, `revenue_aggregate.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified Accounting, budget and statistical snapshots
   ↓
Src Fiscal Aggregates interface composition
   ↓
reconciled fiscal views and reporting
~~~

# Scalability

No semantic limit is imposed on eligible fiscal aggregates module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `MappingAmbiguous`, `PairMissing`, `CoverageUnverified`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `SnapshotId`, `MappingEdition`, `SourceKey`, `CounterpartyRef`, `Currency`, `CoverageStatus`, `OriginalAmount`, `BridgeAdjustment`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. Two snapshots total the same amount but a loan is tied to a wrong counterparty. Cutoff reconciliation and elimination are blocked for that item; neither source ledger changes. For this module, compare closure over `aggregate_context.rs`, `aggregate_definition.rs`, `aggregate_revision.rs`, `cash_surplus_deficit.rs`, `expenditure_aggregate.rs`, `expense_aggregate.rs`, `financing_requirement.rs`, `gross_debt_reference.rs`, `net_debt_reference.rs`, `net_financial_worth.rs`, `net_lending_borrowing.rs`, `operating_balance.rs`, `overall_balance.rs`, `primary_balance.rs`, `public_sector_net_worth.rs`, `revenue_aggregate.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
