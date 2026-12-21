<!-- Src Budget Authorisation interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `approved_budget_reference.rs`, `authorisation_conditions.rs`, `authorisation_expiry.rs`, `authorisation_publication.rs`, `authorisation_revision.rs`, `budget_authorisation.rs`, `effective_date.rs`, `funding_source_authorisation.rs`, `legislative_approval.rs`, `legislative_budget_reference.rs`, `programme_authorisation.rs`, `verification.rs`, `vote_authorisation.rs`. The pinned owner design declares `src/budget_authorisation/mod.rs` at line 1041.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Qualify authority and releases within fund, purpose, currency, period and enacted limit. Supplementary budgets and transfers of authority preserve old revisions and cannot expand or revive expired powers without evidence. Budgeting alone owns consumption and remaining quantities. Expose these declared child interfaces: `appropriation_act_reference.rs`, `approved_budget_reference.rs`, `authorisation_conditions.rs`, `authorisation_expiry.rs`, `authorisation_publication.rs`, `authorisation_revision.rs`, `budget_authorisation.rs`, `effective_date.rs`, `funding_source_authorisation.rs`, `legislative_approval.rs`, `legislative_budget_reference.rs`, `programme_authorisation.rs`, `verification.rs`, `vote_authorisation.rs`. Importing them does not grant fiscal authority or perform an effect. Verify the declared composition of these previously qualified child contracts: `approved_budget_reference.rs`, `authorisation_conditions.rs`, `authorisation_expiry.rs`, `authorisation_publication.rs`, `authorisation_revision.rs`, `budget_authorisation.rs`, `effective_date.rs`, `funding_source_authorisation.rs`, `legislative_approval.rs`, `legislative_budget_reference.rs`, `programme_authorisation.rs`, `verification.rs`, `vote_authorisation.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
enacted budget and approved fiscal changes
   ↓
Src Budget Authorisation interface composition
   ↓
Budgeting authority and spending controls
~~~

# Scalability

No semantic limit is imposed on eligible budget authorisation module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `AuthorityUnavailable`, `LimitExceeded`, `PurposeMismatch`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `AuthorityId`, `AuthorityRevision`, `FiscalPeriod`, `BookId`, `FundId`, `PurposeId`, `Currency`, `AuthorizedAmount`, `ValidUntil`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. An authority of USD 100 is enacted but only USD 60 released. A USD 70 commitment cannot proceed on that allotment; a separately enacted USD 20 increase changes only the later approved edition. For this module, compare closure over `approved_budget_reference.rs`, `authorisation_conditions.rs`, `authorisation_expiry.rs`, `authorisation_publication.rs`, `authorisation_revision.rs`, `budget_authorisation.rs`, `effective_date.rs`, `funding_source_authorisation.rs`, `legislative_approval.rs`, `legislative_budget_reference.rs`, `programme_authorisation.rs`, `verification.rs`, `vote_authorisation.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
