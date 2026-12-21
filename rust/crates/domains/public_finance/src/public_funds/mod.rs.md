<!-- Src Public Funds interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `accounting_reference.rs`, `expenditure_eligibility.rs`, `fund_administrator_reference.rs`, `fund_authority.rs`, `fund_closure.rs`, `fund_eligibility.rs`, `fund_establishment.rs`, `fund_mandate.rs`, `fund_purpose.rs`, `fund_reference.rs`, `fund_restrictions.rs`, `fund_revision.rs`, `interfund_authority.rs`, `reconciliation.rs`, `revenue_assignment.rs`. The pinned owner design declares `src/public_funds/mod.rs` at line 804.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Track donor restriction, allocation and receipt independently by both authorities. A grant award or outgoing instruction does not show money reached the recipient. Allocation conserves exact total plus explicit unassigned amount in one currency and does not execute transfers. Expose these declared child interfaces: `accounting_reference.rs`, `categories/`, `expenditure_eligibility.rs`, `fund_administrator_reference.rs`, `fund_authority.rs`, `fund_closure.rs`, `fund_eligibility.rs`, `fund_establishment.rs`, `fund_mandate.rs`, `fund_purpose.rs`, `fund_reference.rs`, `fund_restrictions.rs`, `fund_revision.rs`, `interfund_authority.rs`, `reconciliation.rs`, `revenue_assignment.rs`. Importing them does not grant fiscal authority or perform an effect. Verify the declared composition of these previously qualified child contracts: `accounting_reference.rs`, `expenditure_eligibility.rs`, `fund_administrator_reference.rs`, `fund_authority.rs`, `fund_closure.rs`, `fund_eligibility.rs`, `fund_establishment.rs`, `fund_mandate.rs`, `fund_purpose.rs`, `fund_reference.rs`, `fund_restrictions.rs`, `fund_revision.rs`, `interfund_authority.rs`, `reconciliation.rs`, `revenue_assignment.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified fund terms and intergovernmental evidence
   ↓
Src Public Funds interface composition
   ↓
fund-control and receiving authority review
~~~

# Scalability

No semantic limit is imposed on eligible public funds module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `EligibilityUnproved`, `CounterpartyUnverified`, `AllocationMismatch`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `FundId`, `SourceGovId`, `DestinationGovId`, `Currency`, `EligibilityRef`, `AllocatorEdition`, `ApprovalRef`, `ReceiptRef`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. A USD 100 restricted grant allocates USD 60 and USD 30 to two eligible programmes; USD 10 remains unassigned. Without recipient evidence the outgoing USD 60 stays unconfirmed and cannot be recorded as received. For this module, compare closure over `accounting_reference.rs`, `expenditure_eligibility.rs`, `fund_administrator_reference.rs`, `fund_authority.rs`, `fund_closure.rs`, `fund_eligibility.rs`, `fund_establishment.rs`, `fund_mandate.rs`, `fund_purpose.rs`, `fund_reference.rs`, `fund_restrictions.rs`, `fund_revision.rs`, `interfund_authority.rs`, `reconciliation.rs`, `revenue_assignment.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
