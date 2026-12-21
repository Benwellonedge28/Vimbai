# Ownership

This file owns the reconciliation contract for Public Finance `tax_revenue_coordination`. Planned target `src/tax_revenue_coordination/reconciliation.rs` appears in the [pinned master](../../PUBLIC-FINANCE-DESIGN.md) at pinned source line 1497. No Rust crate exists here at this pin.

# Does not own

This file does not own Budgeting consumption, Accounting recognition, Ledger posting, Treasury cash execution, legal determinations, access grants, or changes to source-owned records. It does not move money.

# Invariants

Separate assessed, forecast, collected, unapplied and recognized revenue. Preserve exact amounts and fiscal cutoff. Tax expenditure is benchmark-dependent analysis, never a payment or determination of liability. Reconciliation binds exact original identity, qualified issuer, source decision and revision; conflicting or incomplete evidence remains separately visible.

Record externally supplied Tax and Treasury evidence without computing statutory obligations; preserve assessed versus collected, credited and recognized amounts even when they coincide.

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

File-specific proposed acceptance (NotRun): Receive synthetic assessed USD80 and Treasury collected USD80 but no Accounting receipt. Show amount matched numerically and unrecognized; add exact scope posting receipt and mark recognition without issuing a new posting.

Original acceptance context: Apply [F](../../PUBLIC-FINANCE-ACCEPTANCE-152.md#f) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.
