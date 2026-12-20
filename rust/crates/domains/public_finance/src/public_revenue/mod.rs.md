<!-- Src Public Revenue interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `collecting_institution_reference.rs`, `reconciliation.rs`, `revenue_accounting_reference.rs`, `revenue_adjustment_reference.rs`, `revenue_assessment_reference.rs`, `revenue_assignment.rs`, `revenue_authority.rs`, `revenue_classification.rs`, `revenue_receipt_reference.rs`, `revenue_receivable_reference.rs`, `revenue_refund_reference.rs`, `revenue_remission_authority.rs`, `revenue_source.rs`, `revenue_source_revision.rs`, `revenue_writeoff_authority.rs`. The pinned owner design declares `src/public_revenue/mod.rs` at line 1442.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Separate assessed, forecast, collected, unapplied and recognized revenue. Preserve exact amounts and fiscal cutoff. Tax expenditure is benchmark-dependent analysis, never a payment or determination of liability. Expose these declared child interfaces: `collecting_institution_reference.rs`, `reconciliation.rs`, `revenue_accounting_reference.rs`, `revenue_adjustment_reference.rs`, `revenue_assessment_reference.rs`, `revenue_assignment.rs`, `revenue_authority.rs`, `revenue_classification.rs`, `revenue_receipt_reference.rs`, `revenue_receivable_reference.rs`, `revenue_refund_reference.rs`, `revenue_remission_authority.rs`, `revenue_source.rs`, `revenue_source_revision.rs`, `revenue_writeoff_authority.rs`. Importing them does not grant fiscal authority or perform an effect. Verify the declared composition of these previously qualified child contracts: `collecting_institution_reference.rs`, `reconciliation.rs`, `revenue_accounting_reference.rs`, `revenue_adjustment_reference.rs`, `revenue_assessment_reference.rs`, `revenue_assignment.rs`, `revenue_authority.rs`, `revenue_classification.rs`, `revenue_receipt_reference.rs`, `revenue_receivable_reference.rs`, `revenue_refund_reference.rs`, `revenue_remission_authority.rs`, `revenue_source.rs`, `revenue_source_revision.rs`, `revenue_writeoff_authority.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified revenue, receivable, collection and tax references
   ↓
Src Public Revenue interface composition
   ↓
fiscal revenue and forecast review
~~~

# Scalability

No semantic limit is imposed on eligible public revenue module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `SourceUnavailable`, `AssessmentPending`, `CollectionUnverified`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `RevenueId`, `CompetentOwner`, `AssessmentBasis`, `ExpectedAmount`, `CollectionEvidence`, `Currency`, `RecognizedReceipt`, `TaxPolicyEdition`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. An assessment of USD 100 and independently verified collection of USD 30 are distinct figures. Unapplied collection does not reduce the authoritative receivable until the owner records its application. For this module, compare closure over `collecting_institution_reference.rs`, `reconciliation.rs`, `revenue_accounting_reference.rs`, `revenue_adjustment_reference.rs`, `revenue_assessment_reference.rs`, `revenue_assignment.rs`, `revenue_authority.rs`, `revenue_classification.rs`, `revenue_receipt_reference.rs`, `revenue_receivable_reference.rs`, `revenue_refund_reference.rs`, `revenue_remission_authority.rs`, `revenue_source.rs`, `revenue_source_revision.rs`, `revenue_writeoff_authority.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
