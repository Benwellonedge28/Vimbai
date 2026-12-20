<!-- Src Going Concern interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `adverse_condition.rs`, `assessment_period.rs`, `cash_flow_forecast_reference.rs`, `covenant_evidence.rs`, `funding_availability_evidence.rs`, `going_concern_assessment.rs`, `going_concern_conclusion.rs`, `liquidity_reference.rs`, `management_assessment_reference.rs`, `material_uncertainty.rs`, `mitigating_action.rs`. The pinned owner design declares `src/going_concern/mod.rs` at line 2379.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Reconcile original qualified source identity, account and exact currency/amount. Assess evidence, not perform recognition, issue postings or change a prior report. A forecast or proposed adjustment is not a posted correction. Expose only the mapped child interfaces from this root: `adverse_condition.rs`, `assessment_period.rs`, `cash_flow_forecast_reference.rs`, `covenant_evidence.rs`, `disclosure_assessment.rs`, `funding_availability_evidence.rs`, `going_concern_assessment.rs`, `going_concern_conclusion.rs`, `liquidity_reference.rs`, `management_assessment_reference.rs`, `material_uncertainty.rs`, `mitigating_action.rs`. Importing them does not create an engagement or grant authority. Verify the declared composition of these previously qualified child contracts: `adverse_condition.rs`, `assessment_period.rs`, `cash_flow_forecast_reference.rs`, `covenant_evidence.rs`, `funding_availability_evidence.rs`, `going_concern_assessment.rs`, `going_concern_conclusion.rs`, `liquidity_reference.rs`, `management_assessment_reference.rs`, `material_uncertainty.rs`, `mitigating_action.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Accounting, Ledger Services and financial evidence owners
   ↓
Src Going Concern interface composition
   ↓
financial assurance review
~~~

# Scalability

No semantic limit is imposed on eligible going concern module surface inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `ReceiptMissing`, `UnreconciledEvidence`, `UnknownCutoff`, `UnverifiedAdjustment`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `OwnerRef`, `LedgerReceiptRef`, `StatementEdition`, `SourceVersion`, `Currency`, `Cutoff`, `Qualification`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** NotRun. Two USD 100 journal references balance but are swapped between two accounts. Amounts agree but assertion fails; an approved adjustment without independent posting evidence is unposted. For this module, compare closure over `adverse_condition.rs`, `assessment_period.rs`, `cash_flow_forecast_reference.rs`, `covenant_evidence.rs`, `funding_availability_evidence.rs`, `going_concern_assessment.rs`, `going_concern_conclusion.rs`, `liquidity_reference.rs`, `management_assessment_reference.rs`, `material_uncertainty.rs`, `mitigating_action.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
