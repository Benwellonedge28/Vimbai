<!-- Src Grant Audit interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `beneficiary_evidence.rs`, `breach_evidence.rs`, `completion_assessment.rs`, `contract_conclusion.rs`, `contract_reference.rs`, `contractual_criteria.rs`, `contractual_performance.rs`, `covenant_assessment.rs`, `eligible_expenditure_assessment.rs`, `funding_conditions.rs`, `milestone_evidence.rs`, `obligation_assessment.rs`, `programme_delivery_assessment.rs`, `project_budget_assessment.rs`, `project_conclusion.rs`, `project_expenditure_assessment.rs`, `project_governance_assessment.rs`, `project_reference.rs`, `restricted_fund_assessment.rs`. The pinned owner design declares `src/grant_audit/mod.rs` at line 2319.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Preserve disclosed assumptions, uncertainty, period, measurement boundary and assurance scope. Verify independently qualified evidence without copying calculation engines or deciding legal duties. Expose only the mapped child interfaces from this root: `beneficiary_evidence.rs`, `breach_evidence.rs`, `completion_assessment.rs`, `contract_conclusion.rs`, `contract_reference.rs`, `contractual_criteria.rs`, `contractual_performance.rs`, `covenant_assessment.rs`, `eligible_expenditure_assessment.rs`, `funding_conditions.rs`, `grant_conclusion.rs`, `grant_reference.rs`, `milestone_evidence.rs`, `obligation_assessment.rs`, `payment_condition_assessment.rs`, `programme_delivery_assessment.rs`, `project_budget_assessment.rs`, `project_conclusion.rs`, `project_expenditure_assessment.rs`, `project_governance_assessment.rs`, `project_reference.rs`, `restricted_fund_assessment.rs`. Importing them does not create an engagement or grant authority. Verify the declared composition of these previously qualified child contracts: `beneficiary_evidence.rs`, `breach_evidence.rs`, `completion_assessment.rs`, `contract_conclusion.rs`, `contract_reference.rs`, `contractual_criteria.rs`, `contractual_performance.rs`, `covenant_assessment.rs`, `eligible_expenditure_assessment.rs`, `funding_conditions.rs`, `milestone_evidence.rs`, `obligation_assessment.rs`, `programme_delivery_assessment.rs`, `project_budget_assessment.rs`, `project_conclusion.rs`, `project_expenditure_assessment.rs`, `project_governance_assessment.rs`, `project_reference.rs`, `restricted_fund_assessment.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
sector references and qualified model/methodology owners
   ↓
Src Grant Audit interface composition
   ↓
specialist assurance review
~~~

# Scalability

No semantic limit is imposed on eligible grant audit module surface inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `BoundaryMismatch`, `MethodUnavailable`, `CoverageIncomplete`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `MandateId`, `SectorProfile`, `SourceSnapshot`, `MethodEdition`, `MeasurementUnit`, `UncertaintyRef`, `Assessment`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** NotRun. A measured zero and a missing environmental reading remain distinct; a model estimate must be labelled as such and does not fill the evidence gap unless an approved method expressly authorizes that qualified treatment. For this module, compare closure over `beneficiary_evidence.rs`, `breach_evidence.rs`, `completion_assessment.rs`, `contract_conclusion.rs`, `contract_reference.rs`, `contractual_criteria.rs`, `contractual_performance.rs`, `covenant_assessment.rs`, `eligible_expenditure_assessment.rs`, `funding_conditions.rs`, `milestone_evidence.rs`, `obligation_assessment.rs`, `programme_delivery_assessment.rs`, `project_budget_assessment.rs`, `project_conclusion.rs`, `project_expenditure_assessment.rs`, `project_governance_assessment.rs`, `project_reference.rs`, `restricted_fund_assessment.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
