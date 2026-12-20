<!-- Public_Finance public service charge reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the public service charge reference contract for Public Finance `non_tax_revenue/service_charges`. Planned target `src/non_tax_revenue/service_charges/public_service_charge_reference.rs` appears in the pinned master at source line 1514. No Rust crate exists here at this pin.

# Does not own

This file does not own Budgeting consumption, Accounting recognition, Ledger posting, Treasury cash execution, legal determinations, access grants, or changes to source-owned records. It does not move money; no external dispatch, physical control, or financial effect.

# Invariants

Separate assessed, forecast, collected, unapplied and recognized revenue. Preserve exact amounts and fiscal cutoff. Tax expenditure is benchmark-dependent analysis, never a payment or determination of liability. Use the versioned qualified public service charge reference; same names across institutions, periods or sources cannot imply equivalence or override historical interpretation.

# Integration

~~~text
qualified revenue, receivable, collection and tax references
   ↓
Public_Finance public service charge reference contract
   ↓
fiscal revenue and forecast review
~~~

# Scalability

No semantic limit is imposed on eligible public service charge reference inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `SourceUnavailable`, `AssessmentPending`, `CollectionUnverified`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `RevenueId`, `CompetentOwner`, `AssessmentBasis`, `ExpectedAmount`, `CollectionEvidence`, `Currency`, `RecognizedReceipt`, `TaxPolicyEdition`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** An assessment of USD 100 and independently verified collection of USD 30 are distinct figures. Unapplied collection does not reduce the authoritative receivable until the owner records its application. Separate synthetic fixture: Fictional internal ledger-and-evidence records only, with no release or execution: Reuse the display label of public service charge reference on a different exact identifier in a second owner namespace. The qualified first identifier stays distinct and the second cannot inherit its classification, relationship or authority.
