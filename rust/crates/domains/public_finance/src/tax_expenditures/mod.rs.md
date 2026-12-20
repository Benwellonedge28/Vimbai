<!-- Src Tax Expenditures interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `behavioural_assumption_reference.rs`, `benchmark_tax_system_reference.rs`, `deduction_reference.rs`, `effectiveness_reference.rs`, `exemption_reference.rs`, `expiry_review.rs`, `policy_objective.rs`, `preferential_rate_reference.rs`, `revenue_forgone_reference.rs`, `tax_credit_reference.rs`, `tax_expenditure_definition.rs`, `tax_holiday_reference.rs`, `verification.rs`. The pinned owner design declares `src/tax_expenditures/mod.rs` at line 2413.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Separate assessed, forecast, collected, unapplied and recognized revenue. Preserve exact amounts and fiscal cutoff. Tax expenditure is benchmark-dependent analysis, never a payment or determination of liability. Expose these declared child interfaces: `behavioural_assumption_reference.rs`, `benchmark_tax_system_reference.rs`, `deduction_reference.rs`, `effectiveness_reference.rs`, `exemption_reference.rs`, `expiry_review.rs`, `policy_objective.rs`, `preferential_rate_reference.rs`, `revenue_forgone_reference.rs`, `tax_credit_reference.rs`, `tax_expenditure_definition.rs`, `tax_holiday_reference.rs`, `verification.rs`. Importing them does not grant fiscal authority or perform an effect. Verify the declared composition of these previously qualified child contracts: `behavioural_assumption_reference.rs`, `benchmark_tax_system_reference.rs`, `deduction_reference.rs`, `effectiveness_reference.rs`, `exemption_reference.rs`, `expiry_review.rs`, `policy_objective.rs`, `preferential_rate_reference.rs`, `revenue_forgone_reference.rs`, `tax_credit_reference.rs`, `tax_expenditure_definition.rs`, `tax_holiday_reference.rs`, `verification.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified revenue, receivable, collection and tax references
   ↓
Src Tax Expenditures interface composition
   ↓
fiscal revenue and forecast review
~~~

# Scalability

No semantic limit is imposed on eligible tax expenditures module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `SourceUnavailable`, `AssessmentPending`, `CollectionUnverified`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `RevenueId`, `CompetentOwner`, `AssessmentBasis`, `ExpectedAmount`, `CollectionEvidence`, `Currency`, `RecognizedReceipt`, `TaxPolicyEdition`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. An assessment of USD 100 and independently verified collection of USD 30 are distinct figures. Unapplied collection does not reduce the authoritative receivable until the owner records its application. For this module, compare closure over `behavioural_assumption_reference.rs`, `benchmark_tax_system_reference.rs`, `deduction_reference.rs`, `effectiveness_reference.rs`, `exemption_reference.rs`, `expiry_review.rs`, `policy_objective.rs`, `preferential_rate_reference.rs`, `revenue_forgone_reference.rs`, `tax_credit_reference.rs`, `tax_expenditure_definition.rs`, `tax_holiday_reference.rs`, `verification.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
