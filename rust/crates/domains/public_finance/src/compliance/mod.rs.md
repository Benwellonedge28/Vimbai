<!-- Src Compliance interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `compliance_evidence.rs`, `fiscal_legislation_reference.rs`, `fiscal_reporting_compliance.rs`, `fiscal_rule_compliance.rs`, `jurisdiction_reference.rs`, `procurement_compliance_reference.rs`. The pinned owner design declares `src/compliance/mod.rs` at line 3689.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Inspection references and controls do not prove independent assurance; signed approval, economic occurrence, current authorization and ledger commitment require separate evidence. No legal determination implied by conformance reporting. Expose these declared child interfaces: `appropriation_compliance.rs`, `borrowing_compliance.rs`, `compliance_evidence.rs`, `disclosure_compliance.rs`, `expenditure_compliance.rs`, `fiscal_legislation_reference.rs`, `fiscal_reporting_compliance.rs`, `fiscal_rule_compliance.rs`, `guarantee_compliance.rs`, `jurisdiction_reference.rs`, `procurement_compliance_reference.rs`, `public_fund_compliance.rs`, `revenue_compliance.rs`, `standards_applicability.rs`, `transfer_compliance.rs`. Importing them does not grant fiscal authority or perform an effect. Verify the declared composition of these previously qualified child contracts: `compliance_evidence.rs`, `fiscal_legislation_reference.rs`, `fiscal_reporting_compliance.rs`, `fiscal_rule_compliance.rs`, `jurisdiction_reference.rs`, `procurement_compliance_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
authorized oversight and source evidence
   ↓
Src Compliance interface composition
   ↓
independent audit and scrutiny review
~~~

# Scalability

No semantic limit is imposed on eligible compliance module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `CoverageUnproved`, `ReceiptMismatch`, `ReviewRequired`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `MandateRef`, `Scope`, `SourceRevision`, `ControlRef`, `ApprovalReceipt`, `PostingReceipt`, `CoverageStatus`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. An appropriation approval is recorded but no durable spending receipt exists. Oversight records approved authority and unverified posting separately; a valid source attachment does not prove a complete trail. For this module, compare closure over `compliance_evidence.rs`, `fiscal_legislation_reference.rs`, `fiscal_reporting_compliance.rs`, `fiscal_rule_compliance.rs`, `jurisdiction_reference.rs`, `procurement_compliance_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
