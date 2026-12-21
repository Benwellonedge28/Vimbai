<!-- Src Impact Sroi interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `attribution.rs`, `deadweight.rs`, `discounting_binding.rs`, `displacement.rs`, `drop_off.rs`, `financial_proxy.rs`, `impact_duration.rs`, `investment_binding.rs`, `methodology_snapshot.rs`, `outcome_valuation.rs`, `present_value_binding.rs`, `sensitivity_binding.rs`, `sroi_assessment.rs`, `sroi_result.rs`, `stakeholder_scope.rs`, `uncertainty.rs`. The pinned owner design declares `src/impact/sroi/mod.rs` at line 1517.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Track observed versus projected impact and denominator completeness. Report issue and independent acceptance are separate; do not claim attestations from automatic calculation. Expose the mapped local interfaces: `attribution.rs`, `deadweight.rs`, `discounting_binding.rs`, `displacement.rs`, `drop_off.rs`, `financial_proxy.rs`, `impact_duration.rs`, `investment_binding.rs`, `methodology_snapshot.rs`, `outcome_valuation.rs`, `present_value_binding.rs`, `sensitivity_binding.rs`, `sroi_assessment.rs`, `sroi_result.rs`, `stakeholder_scope.rs`, `uncertainty.rs`. Merely importing the module performs no persistence, notification or payment. Verify the declared composition of these previously qualified child contracts: `attribution.rs`, `deadweight.rs`, `discounting_binding.rs`, `displacement.rs`, `drop_off.rs`, `financial_proxy.rs`, `impact_duration.rs`, `investment_binding.rs`, `methodology_snapshot.rs`, `outcome_valuation.rs`, `present_value_binding.rs`, `sensitivity_binding.rs`, `sroi_assessment.rs`, `sroi_result.rs`, `stakeholder_scope.rs`, `uncertainty.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified outcomes, reporting framework and reviewed evidence
   ↓
Src Impact Sroi interface composition
   ↓
authorized stakeholders and oversight review
~~~

# Scalability

No semantic limit is imposed on eligible impact / sroi module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InsufficientObservation`, `UnapprovedDisclosure`, `AcceptanceUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `indicator_edition`, `cohort_cutoff`, `observed_result_ref`, `report_revision`, `publication_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. With no observations, a programme does not report zero impact or a pass. Approved aggregate publication does not confirm donor delivery or acceptance. For this module, compare closure over `attribution.rs`, `deadweight.rs`, `discounting_binding.rs`, `displacement.rs`, `drop_off.rs`, `financial_proxy.rs`, `impact_duration.rs`, `investment_binding.rs`, `methodology_snapshot.rs`, `outcome_valuation.rs`, `present_value_binding.rs`, `sensitivity_binding.rs`, `sroi_assessment.rs`, `sroi_result.rs`, `stakeholder_scope.rs`, `uncertainty.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
