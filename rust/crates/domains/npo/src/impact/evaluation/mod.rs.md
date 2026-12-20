<!-- Src Impact Evaluation composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src impact evaluation module surface and declared child composition, including `attribution.rs`, `contribution_analysis.rs`, `counterfactual_binding.rs`, `evaluation_method.rs`, `evaluation_plan.rs`, `evaluation_result.rs`, `evidence_quality.rs`. The pinned owner design declares `src/impact/evaluation/mod.rs` at line 1469.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Track observed versus projected impact and denominator completeness. Report issue and independent acceptance are separate; do not claim attestations from automatic calculation. Expose the mapped local interfaces: `attribution.rs`, `contribution_analysis.rs`, `counterfactual_binding.rs`, `evaluation_method.rs`, `evaluation_plan.rs`, `evaluation_result.rs`, `evidence_quality.rs`. Merely importing the module performs no persistence, notification or payment. Keep the previously verified interfaces `attribution.rs`, `contribution_analysis.rs`, `counterfactual_binding.rs`, `evaluation_method.rs`, `evaluation_plan.rs`, `evaluation_result.rs`, `evidence_quality.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
qualified outcomes, reporting framework and reviewed evidence
   ↓
Src Impact Evaluation composition boundary
   ↓
authorized stakeholders and oversight review
~~~

# Scalability

No semantic limit is imposed on eligible impact / evaluation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InsufficientObservation`, `UnapprovedDisclosure`, `AcceptanceUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `indicator_edition`, `cohort_cutoff`, `observed_result_ref`, `report_revision`, `publication_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. With no observations, a programme does not report zero impact or a pass. Approved aggregate publication does not confirm donor delivery or acceptance. Exercise the composition with the verified neighboring interfaces `attribution.rs`, `contribution_analysis.rs`, `counterfactual_binding.rs`, `evaluation_method.rs`, `evaluation_plan.rs`, `evaluation_result.rs`, `evidence_quality.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
