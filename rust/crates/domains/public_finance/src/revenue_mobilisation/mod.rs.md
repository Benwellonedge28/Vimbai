<!-- Src Revenue Mobilisation interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `collection_efficiency_reference.rs`, `collection_performance.rs`, `mobilisation_measure.rs`, `mobilisation_strategy.rs`, `revenue_capacity_reference.rs`, `revenue_concentration.rs`, `revenue_forecast_reference.rs`, `revenue_gap_reference.rs`, `revenue_leakage_signal.rs`, `revenue_target.rs`, `verification.rs`. The pinned owner design declares `src/revenue_mobilisation/mod.rs` at line 1464.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Separate assessed, forecast, collected, unapplied and recognized revenue. Preserve exact amounts and fiscal cutoff. Tax expenditure is benchmark-dependent analysis, never a payment or determination of liability. Expose these declared child interfaces: `collection_efficiency_reference.rs`, `collection_performance.rs`, `mobilisation_measure.rs`, `mobilisation_strategy.rs`, `revenue_capacity_reference.rs`, `revenue_concentration.rs`, `revenue_forecast_reference.rs`, `revenue_gap_reference.rs`, `revenue_leakage_signal.rs`, `revenue_target.rs`, `verification.rs`. Importing them does not grant fiscal authority or perform an effect. Verify the declared composition of these previously qualified child contracts: `collection_efficiency_reference.rs`, `collection_performance.rs`, `mobilisation_measure.rs`, `mobilisation_strategy.rs`, `revenue_capacity_reference.rs`, `revenue_concentration.rs`, `revenue_forecast_reference.rs`, `revenue_gap_reference.rs`, `revenue_leakage_signal.rs`, `revenue_target.rs`, `verification.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified revenue, receivable, collection and tax references
   ↓
Src Revenue Mobilisation interface composition
   ↓
fiscal revenue and forecast review
~~~

# Scalability

No semantic limit is imposed on eligible revenue mobilisation module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `SourceUnavailable`, `AssessmentPending`, `CollectionUnverified`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `RevenueId`, `CompetentOwner`, `AssessmentBasis`, `ExpectedAmount`, `CollectionEvidence`, `Currency`, `RecognizedReceipt`, `TaxPolicyEdition`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. An assessment of USD 100 and independently verified collection of USD 30 are distinct figures. Unapplied collection does not reduce the authoritative receivable until the owner records its application. For this module, compare closure over `collection_efficiency_reference.rs`, `collection_performance.rs`, `mobilisation_measure.rs`, `mobilisation_strategy.rs`, `revenue_capacity_reference.rs`, `revenue_concentration.rs`, `revenue_forecast_reference.rs`, `revenue_gap_reference.rs`, `revenue_leakage_signal.rs`, `revenue_target.rs`, `verification.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
