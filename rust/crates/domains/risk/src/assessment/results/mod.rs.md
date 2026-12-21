<!-- Src Assessment Results interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `assessment_comparison.rs`, `assessment_confidence.rs`, `assessment_result.rs`, `current_risk.rs`, `inherent_risk.rs`, `residual_risk.rs`, `target_risk.rs`. The pinned owner design declares `src/assessment/results/mod.rs` at line 340.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Distinguish observed exposures, projections and simulated outcomes. Unsupported assumptions or missing coverage cannot yield sourced zero; outputs do not execute transactions or postings. Expose the mapped local interfaces: `assessment_comparison.rs`, `assessment_confidence.rs`, `assessment_result.rs`, `current_risk.rs`, `inherent_risk.rs`, `residual_risk.rs`, `target_risk.rs`. Importing the module commits nothing and changes no authority. Verify the declared composition of these previously qualified child contracts: `assessment_comparison.rs`, `assessment_confidence.rs`, `assessment_result.rs`, `current_risk.rs`, `inherent_risk.rs`, `residual_risk.rs`, `target_risk.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified input snapshot and reviewed assumptions
   ↓
Src Assessment Results interface composition
   ↓
risk estimates and financial owner review
~~~

# Scalability

No semantic limit is imposed on eligible assessment / results module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MissingExposure`, `MethodUnsupported`, `CurrencyMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scenario_id`, `source_cutoff`, `exposure_ref`, `currency`, `method_ref`, `result_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. USD100 measured exposure and EUR100 exposure have no approved FX basis. Keep both scoped amounts instead of collapsing into 200 or silently assuming a rate. For this module, compare closure over `assessment_comparison.rs`, `assessment_confidence.rs`, `assessment_result.rs`, `current_risk.rs`, `inherent_risk.rs`, `residual_risk.rs`, `target_risk.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
