<!-- Src Sampling Evaluation composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src sampling evaluation module surface and declared child composition, including `anomalous_error.rs`, `confidence_bound_reference.rs`, `deviation_evaluation.rs`, `misstatement_projection.rs`, `sample_conclusion.rs`, `sample_evaluation.rs`, `sampling_uncertainty.rs`, `upper_error_limit.rs`. The pinned owner design declares `src/sampling/evaluation/mod.rs` at line 1094.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Record completeness, selection eligibility, explicitly approved statistical or nonstatistical method, and seed where used. Delegate mathematics to Statistics and preserve uncertainty. Missing amounts are not zero; a targeted sample cannot claim a statistical bound. Expose only the mapped child interfaces from this root: `anomalous_error.rs`, `confidence_bound_reference.rs`, `deviation_evaluation.rs`, `misstatement_projection.rs`, `sample_conclusion.rs`, `sample_evaluation.rs`, `sampling_uncertainty.rs`, `upper_error_limit.rs`. Importing them does not create an engagement or grant authority. Keep the previously verified interfaces `anomalous_error.rs`, `confidence_bound_reference.rs`, `deviation_evaluation.rs`, `misstatement_projection.rs`, `sample_conclusion.rs`, `sample_evaluation.rs`, `sampling_uncertainty.rs`, `upper_error_limit.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
qualified frozen population and approved method
   ↓
Src Sampling Evaluation composition boundary
   ↓
sample evaluation and engagement review
~~~

# Scalability

No semantic limit is imposed on eligible sampling / evaluation module surface inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `IncompletePopulation`, `UnsupportedMethod`, `ConfidenceInvalid`, `UnevaluableSample`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `PopulationId`, `Snapshot`, `MethodEdition`, `SelectionSeed`, `SelectedIds`, `Currency`, `Confidence`, `EvaluationStatus`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** NotRun. With 10 eligible population rows on one pinned snapshot, selecting 4 under a preapproved design records four distinct IDs, the seed and method. Reordering input preserves selection. A separate targeted sample makes no statistical inference; 0.95 renders 95%, not 9500%. Exercise the composition with the verified neighboring interfaces `anomalous_error.rs`, `confidence_bound_reference.rs`, `deviation_evaluation.rs`, `misstatement_projection.rs`, `sample_conclusion.rs`, `sample_evaluation.rs`, `sampling_uncertainty.rs`, `upper_error_limit.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
