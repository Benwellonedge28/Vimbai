<!-- Src Populations interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `duplicate_detection.rs`, `excluded_item.rs`, `population.rs`, `population_completeness.rs`, `population_definition.rs`, `population_filter.rs`, `population_item.rs`, `population_partition.rs`, `population_reconciliation.rs`, `population_snapshot.rs`, `population_source.rs`, `population_validation.rs`, `population_watermark.rs`. The pinned owner design declares `src/populations/mod.rs` at line 1190.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Record completeness, selection eligibility, explicitly approved statistical or nonstatistical method, and seed where used. Delegate mathematics to Statistics and preserve uncertainty. Missing amounts are not zero; a targeted sample cannot claim a statistical bound. Expose only the mapped child interfaces from this root: `duplicate_detection.rs`, `excluded_item.rs`, `population.rs`, `population_completeness.rs`, `population_definition.rs`, `population_filter.rs`, `population_item.rs`, `population_partition.rs`, `population_reconciliation.rs`, `population_snapshot.rs`, `population_source.rs`, `population_validation.rs`, `population_watermark.rs`. Importing them does not create an engagement or grant authority. Verify the declared composition of these previously qualified child contracts: `duplicate_detection.rs`, `excluded_item.rs`, `population.rs`, `population_completeness.rs`, `population_definition.rs`, `population_filter.rs`, `population_item.rs`, `population_partition.rs`, `population_reconciliation.rs`, `population_snapshot.rs`, `population_source.rs`, `population_validation.rs`, `population_watermark.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified frozen population and approved method
   ↓
Src Populations interface composition
   ↓
sample evaluation and engagement review
~~~

# Scalability

No semantic limit is imposed on eligible populations module surface inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `IncompletePopulation`, `UnsupportedMethod`, `ConfidenceInvalid`, `UnevaluableSample`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `PopulationId`, `Snapshot`, `MethodEdition`, `SelectionSeed`, `SelectedIds`, `Currency`, `Confidence`, `EvaluationStatus`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** NotRun. With 10 eligible population rows on one pinned snapshot, selecting 4 under a preapproved design records four distinct IDs, the seed and method. Reordering input preserves selection. A separate targeted sample makes no statistical inference; 0.95 renders 95%, not 9500%. For this module, compare closure over `duplicate_detection.rs`, `excluded_item.rs`, `population.rs`, `population_completeness.rs`, `population_definition.rs`, `population_filter.rs`, `population_item.rs`, `population_partition.rs`, `population_reconciliation.rs`, `population_snapshot.rs`, `population_source.rs`, `population_validation.rs`, `population_watermark.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
