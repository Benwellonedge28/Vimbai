<!-- Src Non Tax Revenue interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `concession_income_reference.rs`, `revenue_authority.rs`, `revenue_category.rs`, `royalty_reference.rs`. The pinned owner design declares `src/non_tax_revenue/mod.rs` at line 1506.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Separate assessed, forecast, collected, unapplied and recognized revenue. Preserve exact amounts and fiscal cutoff. Tax expenditure is benchmark-dependent analysis, never a payment or determination of liability. Expose these declared child interfaces: `concession_income_reference.rs`, `fees/`, `penalties/`, `property_income/`, `reconciliation.rs`, `revenue_authority.rs`, `revenue_category.rs`, `royalty_reference.rs`, `service_charges/`. Importing them does not grant fiscal authority or perform an effect. Verify the declared composition of these previously qualified child contracts: `concession_income_reference.rs`, `revenue_authority.rs`, `revenue_category.rs`, `royalty_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified revenue, receivable, collection and tax references
   ↓
Src Non Tax Revenue interface composition
   ↓
fiscal revenue and forecast review
~~~

# Scalability

No semantic limit is imposed on eligible non tax revenue module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `SourceUnavailable`, `AssessmentPending`, `CollectionUnverified`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `RevenueId`, `CompetentOwner`, `AssessmentBasis`, `ExpectedAmount`, `CollectionEvidence`, `Currency`, `RecognizedReceipt`, `TaxPolicyEdition`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. An assessment of USD 100 and independently verified collection of USD 30 are distinct figures. Unapplied collection does not reduce the authoritative receivable until the owner records its application. For this module, compare closure over `concession_income_reference.rs`, `revenue_authority.rs`, `revenue_category.rs`, `royalty_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
