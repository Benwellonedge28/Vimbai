# Ownership

This file owns the reconciliation contract for Public Finance `virements`. Planned target `src/virements/reconciliation.rs` appears in the [pinned master](../../PUBLIC-FINANCE-DESIGN.md) at pinned source line 1189. No Rust crate exists here at this pin.

# Does not own

This file does not own Budgeting consumption, Accounting recognition, Ledger posting, Treasury cash execution, legal determinations, access grants, or changes to source-owned records. It does not move money.

# Invariants

Qualify authority and releases within fund, purpose, currency, period and enacted limit. Supplementary budgets and transfers of authority preserve old revisions and cannot expand or revive expired powers without evidence. Budgeting alone owns consumption and remaining quantities. Reconciliation binds exact original identity, qualified issuer, source decision and revision; conflicting or incomplete evidence remains separately visible.

Compare exact source/destination authority and dated balanced ledgers as a budget movement, never cash transfer. A one-sided receipt leaves the paired result unqualified.

# Integration

```text
enacted budget and approved fiscal changes
   ↓
reconciliation
   ↓
Budgeting authority and spending controls
```

Check current eligibility and qualified owner records, then record references and evidence status. A consultation result, report, analytical estimate or command acknowledgement confers no financial effect.

# Scalability

No semantic limit is imposed on eligible reconciliation inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `AuthorityUnavailable`, `LimitExceeded`, `PurposeMismatch`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `AuthorityId`, `AuthorityRevision`, `FiscalPeriod`, `BookId`, `FundId`, `PurposeId`, `Currency`, `AuthorizedAmount`, `ValidUntil`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): Provide USD12 recorded decrease and USD12 proposed increase for the same authorization. Require unverified pair until independent matching destination evidence, then confirm no cash entry.

Original acceptance context: Apply [B](../../PUBLIC-FINANCE-ACCEPTANCE-152.md#b) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.
