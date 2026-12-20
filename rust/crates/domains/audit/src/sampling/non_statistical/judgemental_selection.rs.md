<!-- Judgemental Selection; planned design only, no implementation claimed. -->

# Ownership

This file owns the judgemental selection contract within Audit `sampling/non_statistical`. Planned target `src/sampling/non_statistical/judgemental_selection.rs` appears in the [pinned master](../../../AUDIT-DESIGN.md) at source line 1067. The planned target `src/sampling/non_statistical/judgemental_selection.rs` is declared in its pinned owner design, line 1067.

# Does not own

This file does not own accounting recognition, source record mutation, ledger posting, financial settlement, access grants, regulatory rules, or reusable statistical or cryptographic primitives.

# Invariants

Record completeness, selection eligibility, explicitly approved statistical or nonstatistical method, and seed where used. Delegate mathematics to Statistics and preserve uncertainty. Missing amounts are not zero; a targeted sample cannot claim a statistical bound. Keep the judgemental selection value attached to the qualified sampling / non statistical work record; presence alone does not cover another scope, assertion, period or status.

# Integration

~~~text
qualified frozen population and approved method
   ↓
Judgemental Selection
   ↓
sample evaluation and engagement review
~~~

# Scalability

No semantic limit is imposed on eligible judgemental selection inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `IncompletePopulation`, `UnsupportedMethod`, `ConfidenceInvalid`, `UnevaluableSample`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `PopulationId`, `Snapshot`, `MethodEdition`, `SelectionSeed`, `SelectedIds`, `Currency`, `Confidence`, `EvaluationStatus`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** NotRun. With 10 eligible population rows on one pinned snapshot, selecting 4 under a preapproved design records four distinct IDs, the seed and method. Reordering input preserves selection. A separate targeted sample makes no statistical inference; 0.95 renders 95%, not 9500%. In the judgemental selection projection, verify the scoped outcome specified in Invariants without assigning a new authoritative state.
