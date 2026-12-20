<!-- Src Sampling Evidence module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named evidence module interfaces, including `evaluation_evidence.rs`, `methodology_evidence.rs`, `population_snapshot.rs`, `sample_snapshot.rs`, `selection_evidence.rs`. The pinned owner design declares `src/sampling/evidence/mod.rs` at line 1105.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Record completeness, selection eligibility, explicitly approved statistical or nonstatistical method, and seed where used. Delegate mathematics to Statistics and preserve uncertainty. Missing amounts are not zero; a targeted sample cannot claim a statistical bound. Expose only the mapped child interfaces from this root: `evaluation_evidence.rs`, `methodology_evidence.rs`, `population_snapshot.rs`, `sample_snapshot.rs`, `selection_evidence.rs`. Importing them does not create an engagement or grant authority. Expose each previously verified child interface only in its declared role: `evaluation_evidence.rs`, `methodology_evidence.rs`, `population_snapshot.rs`, `sample_snapshot.rs`, `selection_evidence.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified frozen population and approved method
   ↓
Src Sampling Evidence module boundary
   ↓
sample evaluation and engagement review
~~~

# Scalability

No semantic limit is imposed on eligible sampling / evidence module surface inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `IncompletePopulation`, `UnsupportedMethod`, `ConfidenceInvalid`, `UnevaluableSample`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `PopulationId`, `Snapshot`, `MethodEdition`, `SelectionSeed`, `SelectedIds`, `Currency`, `Confidence`, `EvaluationStatus`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** NotRun. With 10 eligible population rows on one pinned snapshot, selecting 4 under a preapproved design records four distinct IDs, the seed and method. Reordering input preserves selection. A separate targeted sample makes no statistical inference; 0.95 renders 95%, not 9500%. In a synthetic composition fixture, import each previously qualified child (`evaluation_evidence.rs`, `methodology_evidence.rs`, `population_snapshot.rs`, `sample_snapshot.rs`, `selection_evidence.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
