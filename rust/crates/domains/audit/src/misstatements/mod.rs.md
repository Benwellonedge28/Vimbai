<!-- Src Misstatements module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named misstatements module interfaces, including `adjustment_request.rs`, `affected_account_reference.rs`, `affected_assertion.rs`, `corrected_misstatement.rs`, `cumulative_effect.rs`, `factual_misstatement.rs`, `judgemental_misstatement.rs`, `management_response.rs`, `misstatement.rs`, `misstatement_conclusion.rs`, `misstatement_register.rs`, `misstatement_type.rs`, `monetary_effect.rs`, `projected_misstatement.rs`, `qualitative_effect.rs`, `uncorrected_misstatement.rs`. The pinned owner design declares `src/misstatements/mod.rs` at line 2445.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Keep materiality, risk flags and numerical thresholds separate from observed misstatements. Require reviewed method and exact currency basis. A risk/analytics/Intelligence signal is not a finding without evaluation, nor an authorized repair. Expose only the mapped child interfaces from this root: `adjustment_request.rs`, `affected_account_reference.rs`, `affected_assertion.rs`, `corrected_misstatement.rs`, `cumulative_effect.rs`, `factual_misstatement.rs`, `judgemental_misstatement.rs`, `management_response.rs`, `materiality_assessment.rs`, `misstatement.rs`, `misstatement_conclusion.rs`, `misstatement_register.rs`, `misstatement_type.rs`, `monetary_effect.rs`, `projected_misstatement.rs`, `qualitative_effect.rs`, `uncorrected_misstatement.rs`. Importing them does not create an engagement or grant authority. Expose each previously verified child interface only in its declared role: `adjustment_request.rs`, `affected_account_reference.rs`, `affected_assertion.rs`, `corrected_misstatement.rs`, `cumulative_effect.rs`, `factual_misstatement.rs`, `judgemental_misstatement.rs`, `management_response.rs`, `misstatement.rs`, `misstatement_conclusion.rs`, `misstatement_register.rs`, `misstatement_type.rs`, `monetary_effect.rs`, `projected_misstatement.rs`, `qualitative_effect.rs`, `uncorrected_misstatement.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified assumptions, exact observations and methodology owners
   ↓
Src Misstatements module boundary
   ↓
materiality and risk review
~~~

# Scalability

No semantic limit is imposed on eligible misstatements module surface inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `MethodMissing`, `CurrencyMismatch`, `SourceUnverified`, `Inconclusive`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `MethodEdition`, `BaseValueRef`, `ExactAmount`, `Currency`, `AssessmentId`, `UncertaintyRef`, `AssuranceStatus`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** NotRun. Two flagged items total USD 600 in the fixture, but only one USD 400 item is a supported misstatement. Report USD 400 confirmed and USD 200 unverified, not USD 600 confirmed. In a synthetic composition fixture, import each previously qualified child (`adjustment_request.rs`, `affected_account_reference.rs`, `affected_assertion.rs`, `corrected_misstatement.rs`, `cumulative_effect.rs`, `factual_misstatement.rs`, `judgemental_misstatement.rs`, `management_response.rs`, `misstatement.rs`, `misstatement_conclusion.rs`, `misstatement_register.rs`, `misstatement_type.rs`, `monetary_effect.rs`, `projected_misstatement.rs`, `qualitative_effect.rs`, `uncorrected_misstatement.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
