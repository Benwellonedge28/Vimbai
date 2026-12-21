<!-- Public_Finance restricted resource reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the restricted resource reference contract for Public Finance `resource_envelopes`. Planned target `src/resource_envelopes/restricted_resource_reference.rs` appears in the pinned master at source line 1003. No Rust crate exists here at this pin.

# Does not own

This file does not own Budgeting consumption, Accounting recognition, Ledger posting, Treasury cash execution, legal determinations, access grants, or changes to source-owned records. It does not move money; no external dispatch, physical control, or financial effect.

# Invariants

Qualify authority and releases within fund, purpose, currency, period and enacted limit. Supplementary budgets and transfers of authority preserve old revisions and cannot expand or revive expired powers without evidence. Budgeting alone owns consumption and remaining quantities. Use the versioned qualified restricted resource reference; same names across institutions, periods or sources cannot imply equivalence or override historical interpretation.

# Integration

~~~text
enacted budget and approved fiscal changes
   ↓
Public_Finance restricted resource reference contract
   ↓
Budgeting authority and spending controls
~~~

# Scalability

No semantic limit is imposed on eligible restricted resource reference inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `AuthorityUnavailable`, `LimitExceeded`, `PurposeMismatch`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `AuthorityId`, `AuthorityRevision`, `FiscalPeriod`, `BookId`, `FundId`, `PurposeId`, `Currency`, `AuthorizedAmount`, `ValidUntil`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** An authority of USD 100 is enacted but only USD 60 released. A USD 70 commitment cannot proceed on that allotment; a separately enacted USD 20 increase changes only the later approved edition. Separate negative fixture: keep the other pinned inputs and the numeric value equal, but substitute the evidence record for restricted resource reference from another Book or owner revision. The current restricted resource reference evidence must not qualify, even with equal values; neither record is rewritten.
