<!-- Src Projects interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `designated_fund_report.rs`, `donor_report.rs`, `fund_balance_report.rs`, `fund_compliance_report.rs`, `fund_movement_report.rs`, `fund_report_context.rs`, `project_budget_report.rs`, `project_commitment_report.rs`, `project_completion_report.rs`, `project_cost_report.rs`, `project_financial_report.rs`, `project_profitability_report.rs`, `project_progress_report.rs`, `project_revenue_report.rs`, `restricted_fund_report.rs`, `unrestricted_fund_report.rs`. The pinned owner design declares `src/projects/mod.rs` at line 1285.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Maintain each Book, institution and sector's chosen measures without embedding domain authority. Planned, observed, approved, accepted, paid and posted events remain different. Protect personal fields in reports and summaries. Expose only declared child interfaces: `designated_fund_report.rs`, `donor_report.rs`, `fund_balance_report.rs`, `fund_compliance_report.rs`, `fund_movement_report.rs`, `fund_report_context.rs`, `grant_utilisation_report.rs`, `project_budget_report.rs`, `project_commitment_report.rs`, `project_completion_report.rs`, `project_cost_report.rs`, `project_financial_report.rs`, `project_profitability_report.rs`, `project_progress_report.rs`, `project_revenue_report.rs`, `restricted_fund_report.rs`, `unrestricted_fund_report.rs`. Import does not render, publish, transmit or grant access. Verify the declared composition of these previously qualified child contracts: `designated_fund_report.rs`, `donor_report.rs`, `fund_balance_report.rs`, `fund_compliance_report.rs`, `fund_movement_report.rs`, `fund_report_context.rs`, `project_budget_report.rs`, `project_commitment_report.rs`, `project_completion_report.rs`, `project_cost_report.rs`, `project_financial_report.rs`, `project_profitability_report.rs`, `project_progress_report.rs`, `project_revenue_report.rs`, `restricted_fund_report.rs`, `unrestricted_fund_report.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified business-owner datasets
   ↓
Src Projects interface composition
   ↓
sector and Book reporting consumers
~~~

# Scalability

No semantic limit is imposed on eligible projects module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EvidenceUnverified`, `OwnerScopeMismatch`, `DisclosureDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `DatasetRef`, `Edition`, `SourceOwner`, `Scope`, `ApparentState`, `VerifiedStatus`, `AmountOrQuantity`, `DisclosurePolicy`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A report shows 10 dispatched, 7 accepted and 3 pending. Dispatch does not create accepted quantities, revenue or published assurance. For this module, compare closure over `designated_fund_report.rs`, `donor_report.rs`, `fund_balance_report.rs`, `fund_compliance_report.rs`, `fund_movement_report.rs`, `fund_report_context.rs`, `project_budget_report.rs`, `project_commitment_report.rs`, `project_completion_report.rs`, `project_cost_report.rs`, `project_financial_report.rs`, `project_profitability_report.rs`, `project_progress_report.rs`, `project_revenue_report.rs`, `restricted_fund_report.rs`, `unrestricted_fund_report.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
