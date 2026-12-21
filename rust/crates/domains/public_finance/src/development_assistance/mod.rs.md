<!-- Src Development Assistance interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `assistance_programme.rs`, `bilateral_assistance.rs`, `budget_support.rs`, `counterpart_funding_reference.rs`, `development_partner_reference.rs`, `disbursement_reference.rs`, `donor_commitment_reference.rs`, `donor_reporting_requirement.rs`, `in_kind_assistance.rs`, `multilateral_assistance.rs`, `project_support.rs`, `reconciliation.rs`, `technical_assistance.rs`. The pinned owner design declares `src/development_assistance/mod.rs` at line 1710.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Track donor restriction, allocation and receipt independently by both authorities. A grant award or outgoing instruction does not show money reached the recipient. Allocation conserves exact total plus explicit unassigned amount in one currency and does not execute transfers. Expose these declared child interfaces: `assistance_programme.rs`, `bilateral_assistance.rs`, `budget_support.rs`, `counterpart_funding_reference.rs`, `development_partner_reference.rs`, `disbursement_reference.rs`, `donor_commitment_reference.rs`, `donor_reporting_requirement.rs`, `in_kind_assistance.rs`, `multilateral_assistance.rs`, `project_support.rs`, `reconciliation.rs`, `technical_assistance.rs`. Importing them does not grant fiscal authority or perform an effect. Verify the declared composition of these previously qualified child contracts: `assistance_programme.rs`, `bilateral_assistance.rs`, `budget_support.rs`, `counterpart_funding_reference.rs`, `development_partner_reference.rs`, `disbursement_reference.rs`, `donor_commitment_reference.rs`, `donor_reporting_requirement.rs`, `in_kind_assistance.rs`, `multilateral_assistance.rs`, `project_support.rs`, `reconciliation.rs`, `technical_assistance.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified fund terms and intergovernmental evidence
   ↓
Src Development Assistance interface composition
   ↓
fund-control and receiving authority review
~~~

# Scalability

No semantic limit is imposed on eligible development assistance module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `EligibilityUnproved`, `CounterpartyUnverified`, `AllocationMismatch`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `FundId`, `SourceGovId`, `DestinationGovId`, `Currency`, `EligibilityRef`, `AllocatorEdition`, `ApprovalRef`, `ReceiptRef`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. A USD 100 restricted grant allocates USD 60 and USD 30 to two eligible programmes; USD 10 remains unassigned. Without recipient evidence the outgoing USD 60 stays unconfirmed and cannot be recorded as received. For this module, compare closure over `assistance_programme.rs`, `bilateral_assistance.rs`, `budget_support.rs`, `counterpart_funding_reference.rs`, `development_partner_reference.rs`, `disbursement_reference.rs`, `donor_commitment_reference.rs`, `donor_reporting_requirement.rs`, `in_kind_assistance.rs`, `multilateral_assistance.rs`, `project_support.rs`, `reconciliation.rs`, `technical_assistance.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
