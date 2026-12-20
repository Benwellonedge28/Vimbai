<!-- Src Results interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `actuarial_value.rs`, `monetary_result.rs`, `pension_result.rs`, `premium_result.rs`, `probability_result.rs`, `projection_result.rs`, `reserve_result.rs`, `result_breakdown.rs`, `result_explanation.rs`, `result_validation.rs`, `scenario_result.rs`, `uncertainty_result.rs`. The pinned owner design declares `src/results/mod.rs` at line 1086.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `actuarial_value`, `monetary_result`, `pension_result`, `premium_result`, `probability_result`, `projection_result`, `reserve_result`, `result_breakdown`, `result_explanation`, `result_validation`, `scenario_result`, `uncertainty_result`. Resolve individual prerequisite evidence before qualified interpretation. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings. Verify the declared composition of these previously qualified child contracts: `actuarial_value.rs`, `monetary_result.rs`, `pension_result.rs`, `premium_result.rs`, `probability_result.rs`, `projection_result.rs`, `reserve_result.rs`, `result_breakdown.rs`, `result_explanation.rs`, `result_validation.rs`, `scenario_result.rs`, `uncertainty_result.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Qualified mathematical outcomes
   ↓
Src Results interface composition
   ↓
Actuarial result representations
~~~

# Scalability

No semantic limit is imposed on valid results records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by pinned run version, partition/seed and qualified original input order. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Bound calculation work, release partial state as explicit incomplete only; no business effects.

# Errors

Use typed BudgetExhausted / Cancelled / PrecisionLoss / NonConverged outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `result_ref`, `measure`, `unit`, `basis`, `exactness`, `qualification`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Execution and result provenance (NotRun). Run two seeded financial-only aggregate projection partitions with exact disjoint cohorts and compare serialized outputs with serial reference. Interrupt one run at a checkpoint; do not infer complete coverage. Resume exact version/seed or return NotReproducible. An execution receipt is a calculation result, never Accounting recognition, underwriting or a paid benefit. For this module, compare closure over `actuarial_value.rs`, `monetary_result.rs`, `pension_result.rs`, `premium_result.rs`, `probability_result.rs`, `projection_result.rs`, `reserve_result.rs`, `result_breakdown.rs`, `result_explanation.rs`, `result_validation.rs`, `scenario_result.rs`, `uncertainty_result.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
