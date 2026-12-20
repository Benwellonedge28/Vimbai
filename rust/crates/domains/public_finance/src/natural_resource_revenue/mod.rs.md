<!-- Src Natural Resource Revenue module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named natural resource revenue module interfaces, including `commodity_exposure_reference.rs`, `concession_revenue_reference.rs`, `extraction_royalty_reference.rs`, `fisheries_revenue_reference.rs`, `forestry_revenue_reference.rs`, `mining_revenue_reference.rs`, `petroleum_revenue_reference.rs`, `production_sharing_reference.rs`, `resource_reference.rs`, `resource_rent_reference.rs`, `resource_revenue_authority.rs`, `resource_revenue_forecast.rs`, `stabilisation_requirement.rs`. The pinned owner design declares `src/natural_resource_revenue/mod.rs` at line 1535.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Separate assessed, forecast, collected, unapplied and recognized revenue. Preserve exact amounts and fiscal cutoff. Tax expenditure is benchmark-dependent analysis, never a payment or determination of liability. Expose these declared child interfaces: `commodity_exposure_reference.rs`, `concession_revenue_reference.rs`, `extraction_royalty_reference.rs`, `fisheries_revenue_reference.rs`, `forestry_revenue_reference.rs`, `mining_revenue_reference.rs`, `petroleum_revenue_reference.rs`, `production_sharing_reference.rs`, `reconciliation.rs`, `resource_reference.rs`, `resource_rent_reference.rs`, `resource_revenue_authority.rs`, `resource_revenue_forecast.rs`, `stabilisation_requirement.rs`. Importing them does not grant fiscal authority or perform an effect. Expose each previously verified child interface only in its declared role: `commodity_exposure_reference.rs`, `concession_revenue_reference.rs`, `extraction_royalty_reference.rs`, `fisheries_revenue_reference.rs`, `forestry_revenue_reference.rs`, `mining_revenue_reference.rs`, `petroleum_revenue_reference.rs`, `production_sharing_reference.rs`, `resource_reference.rs`, `resource_rent_reference.rs`, `resource_revenue_authority.rs`, `resource_revenue_forecast.rs`, `stabilisation_requirement.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified revenue, receivable, collection and tax references
   ↓
Src Natural Resource Revenue module boundary
   ↓
fiscal revenue and forecast review
~~~

# Scalability

No semantic limit is imposed on eligible natural resource revenue module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `SourceUnavailable`, `AssessmentPending`, `CollectionUnverified`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `RevenueId`, `CompetentOwner`, `AssessmentBasis`, `ExpectedAmount`, `CollectionEvidence`, `Currency`, `RecognizedReceipt`, `TaxPolicyEdition`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. An assessment of USD 100 and independently verified collection of USD 30 are distinct figures. Unapplied collection does not reduce the authoritative receivable until the owner records its application. In a synthetic composition fixture, import each previously qualified child (`commodity_exposure_reference.rs`, `concession_revenue_reference.rs`, `extraction_royalty_reference.rs`, `fisheries_revenue_reference.rs`, `forestry_revenue_reference.rs`, `mining_revenue_reference.rs`, `petroleum_revenue_reference.rs`, `production_sharing_reference.rs`, `resource_reference.rs`, `resource_rent_reference.rs`, `resource_revenue_authority.rs`, `resource_revenue_forecast.rs`, `stabilisation_requirement.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
