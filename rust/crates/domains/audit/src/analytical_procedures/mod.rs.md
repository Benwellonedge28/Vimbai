<!-- Src Analytical Procedures interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `acceptable_difference.rs`, `actual_value_reference.rs`, `analytical_conclusion.rs`, `analytical_procedure.rs`, `analytical_review.rs`, `corroborating_evidence.rs`, `expectation_definition.rs`, `expectation_methodology.rs`, `expectation_precision.rs`, `expected_value_reference.rs`, `unexpected_relationship.rs`, `variance_investigation.rs`. The pinned owner design declares `src/analytical_procedures/mod.rs` at line 1263.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Keep materiality, risk flags and numerical thresholds separate from observed misstatements. Require reviewed method and exact currency basis. A risk/analytics/Intelligence signal is not a finding without evaluation, nor an authorized repair. Expose only the mapped child interfaces from this root: `acceptable_difference.rs`, `actual_value_reference.rs`, `analytical_conclusion.rs`, `analytical_procedure.rs`, `analytical_review.rs`, `corroborating_evidence.rs`, `expectation_definition.rs`, `expectation_methodology.rs`, `expectation_precision.rs`, `expected_value_reference.rs`, `unexpected_relationship.rs`, `variance_investigation.rs`. Importing them does not create an engagement or grant authority. Verify the declared composition of these previously qualified child contracts: `acceptable_difference.rs`, `actual_value_reference.rs`, `analytical_conclusion.rs`, `analytical_procedure.rs`, `analytical_review.rs`, `corroborating_evidence.rs`, `expectation_definition.rs`, `expectation_methodology.rs`, `expectation_precision.rs`, `expected_value_reference.rs`, `unexpected_relationship.rs`, `variance_investigation.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified assumptions, exact observations and methodology owners
   ↓
Src Analytical Procedures interface composition
   ↓
materiality and risk review
~~~

# Scalability

No semantic limit is imposed on eligible analytical procedures module surface inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `MethodMissing`, `CurrencyMismatch`, `SourceUnverified`, `Inconclusive`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `MethodEdition`, `BaseValueRef`, `ExactAmount`, `Currency`, `AssessmentId`, `UncertaintyRef`, `AssuranceStatus`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** NotRun. Two flagged items total USD 600 in the fixture, but only one USD 400 item is a supported misstatement. Report USD 400 confirmed and USD 200 unverified, not USD 600 confirmed. For this module, compare closure over `acceptable_difference.rs`, `actual_value_reference.rs`, `analytical_conclusion.rs`, `analytical_procedure.rs`, `analytical_review.rs`, `corroborating_evidence.rs`, `expectation_definition.rs`, `expectation_methodology.rs`, `expectation_precision.rs`, `expected_value_reference.rs`, `unexpected_relationship.rs`, `variance_investigation.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
