# Ownership

This file owns the reconciliation contract for Public Finance `natural_resource_revenue`. Planned target `src/natural_resource_revenue/reconciliation.rs` appears in the [pinned master](../../PUBLIC-FINANCE-DESIGN.md) at pinned source line 1549. No Rust crate exists here at this pin.

# Does not own

This file does not own Budgeting consumption, Accounting recognition, Ledger posting, Treasury cash execution, legal determinations, access grants, or changes to source-owned records. It does not move money.

# Invariants

Separate assessed, forecast, collected, unapplied and recognized revenue. Preserve exact amounts and fiscal cutoff. Tax expenditure is benchmark-dependent analysis, never a payment or determination of liability. Reconciliation binds exact original identity, qualified issuer, source decision and revision; conflicting or incomplete evidence remains separately visible.

Separate forecast, assessed amount, collection, allocation and recognized public revenue by source contract and effective scope. An equal amount cannot fill a missing recognition receipt.

# Integration

```text
qualified revenue, receivable, collection and tax references
   ↓
reconciliation
   ↓
fiscal revenue and forecast review
```

Check current eligibility and qualified owner records, then record references and evidence status. A consultation result, report, analytical estimate or command acknowledgement confers no financial effect.

# Scalability

No semantic limit is imposed on eligible reconciliation inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `SourceUnavailable`, `AssessmentPending`, `CollectionUnverified`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `RevenueId`, `CompetentOwner`, `AssessmentBasis`, `ExpectedAmount`, `CollectionEvidence`, `Currency`, `RecognizedReceipt`, `TaxPolicyEdition`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): Forecast USD70 and collect USD70 under approved record R1. With no posted owner receipt, show collected and unrecognized; a same-value R2 receipt cannot qualify R1.

Original acceptance context: Apply [F](../../PUBLIC-FINANCE-ACCEPTANCE-152.md#f) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.
