<!-- Warrant Identity typed evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the warrant identity contract for Public Finance `warrants`. Planned target `src/warrants/warrant_identity.rs` appears in the [pinned master](../../PUBLIC-FINANCE-DESIGN.md) at source line 1200. No Rust crate exists here at this pin. The pinned owner design declares `src/warrants/warrant_identity.rs` at line 1200.

# Does not own

This file does not own Budgeting consumption, Accounting recognition, Ledger posting, Treasury cash execution, legal determinations, access grants, or changes to source-owned records. It does not move money.

# Invariants

Qualify authority and releases within fund, purpose, currency, period and enacted limit. Supplementary budgets and transfers of authority preserve old revisions and cannot expand or revive expired powers without evidence. Budgeting alone owns consumption and remaining quantities. Qualify warrant identity against enactment, scoped purpose, fiscal period and current decision rights. Mere linkage, historical approval and workflow state cannot authorize a new effect.

# Integration

~~~text
enacted budget and approved fiscal changes
   ↓
Warrant Identity typed evidence
   ↓
Budgeting authority and spending controls
~~~

# Scalability

No semantic limit is imposed on eligible warrant identity inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `AuthorityUnavailable`, `LimitExceeded`, `PurposeMismatch`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `AuthorityId`, `AuthorityRevision`, `FiscalPeriod`, `BookId`, `FundId`, `PurposeId`, `Currency`, `AuthorizedAmount`, `ValidUntil`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. An authority of USD 100 is enacted but only USD 60 released. A USD 70 commitment cannot proceed on that allotment; a separately enacted USD 20 increase changes only the later approved edition. For this typed boundary: Compare exact 12.340001 and 12.340002 in the same approved `Currency`. Preserve their distinct `AuthorizedAmount` values and return unsupported precision explicitly if the edition cannot represent them; never turn missing into zero. Use a local synthetic fixture; observe no source writes.
