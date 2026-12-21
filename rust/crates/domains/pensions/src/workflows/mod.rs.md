<!-- Src Workflows interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `amendment_approval.rs`, `approval_context.rs`, `approval_reference.rs`, `approval_requirement.rs`, `benefit_approval.rs`, `benefit_workflow.rs`, `contribution_workflow.rs`, `correction_approval.rs`, `enrolment_workflow.rs`, `exception_workflow.rs`, `funding_workflow.rs`, `retirement_workflow.rs`, `segregation_of_duties.rs`, `transfer_approval.rs`, `transfer_workflow.rs`, `valuation_approval.rs`, `valuation_workflow.rs`, `wind_up_workflow.rs`, `withdrawal_approval.rs`, `withdrawal_workflow.rs`, `workflow_reference.rs`. The pinned owner design declares `src/workflows/mod.rs` at line 1993.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Recheck approved recipient, period and content version at issue and delivery; projections and verified statement facts remain labeled. Expose only mapped local interfaces: `amendment_approval.rs`, `approval_context.rs`, `approval_reference.rs`, `approval_requirement.rs`, `benefit_approval.rs`, `benefit_workflow.rs`, `contribution_workflow.rs`, `correction_approval.rs`, `enrolment_workflow.rs`, `exception_workflow.rs`, `funding_workflow.rs`, `retirement_workflow.rs`, `segregation_of_duties.rs`, `transfer_approval.rs`, `transfer_workflow.rs`, `valuation_approval.rs`, `valuation_workflow.rs`, `wind_up_workflow.rs`, `withdrawal_approval.rs`, `withdrawal_workflow.rs`, `workflow_reference.rs`. Importing the module does not advance a business state. Verify the declared composition of these previously qualified child contracts: `amendment_approval.rs`, `approval_context.rs`, `approval_reference.rs`, `approval_requirement.rs`, `benefit_approval.rs`, `benefit_workflow.rs`, `contribution_workflow.rs`, `correction_approval.rs`, `enrolment_workflow.rs`, `exception_workflow.rs`, `funding_workflow.rs`, `retirement_workflow.rs`, `segregation_of_duties.rs`, `transfer_approval.rs`, `transfer_workflow.rs`, `valuation_approval.rs`, `valuation_workflow.rs`, `wind_up_workflow.rs`, `withdrawal_approval.rs`, `withdrawal_workflow.rs`, `workflow_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
scoped member and scheme records
   ↓
Src Workflows interface composition
   ↓
authorized statement review and delivery
~~~

# Scalability

No semantic limit is imposed on eligible workflows module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DisclosureDenied`, `EditionChanged`, `DeliveryUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `report_revision`, `access_decision_ref`, `approval_ref`, `delivery_receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A beneficiary was authorized at report generation but is revoked before delivery; do not disclose report bytes or metadata, and retain the original review evidence. For this module, compare closure over `amendment_approval.rs`, `approval_context.rs`, `approval_reference.rs`, `approval_requirement.rs`, `benefit_approval.rs`, `benefit_workflow.rs`, `contribution_workflow.rs`, `correction_approval.rs`, `enrolment_workflow.rs`, `exception_workflow.rs`, `funding_workflow.rs`, `retirement_workflow.rs`, `segregation_of_duties.rs`, `transfer_approval.rs`, `transfer_workflow.rs`, `valuation_approval.rs`, `valuation_workflow.rs`, `wind_up_workflow.rs`, `withdrawal_approval.rs`, `withdrawal_workflow.rs`, `workflow_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
