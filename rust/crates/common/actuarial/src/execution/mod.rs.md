<!-- Src Execution interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `batch_projection.rs`, `cancellation_reference.rs`, `cohort_projection.rs`, `execution_budget.rs`, `execution_plan.rs`, `incremental_projection.rs`, `partitioned_projection.rs`, `streaming_projection.rs`. The pinned owner design declares `src/execution/mod.rs` at line 1072.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `actuarial_engine`, `batch_projection`, `cancellation_reference`, `cohort_projection`, `execution_budget`, `execution_context`, `execution_plan`, `execution_receipt`, `incremental_projection`, `partitioned_projection`, `streaming_projection`. Resolve individual prerequisite evidence before qualified interpretation. Preserve pure typed aggregate inputs, scope, method and precision. Calculated results do not determine individual eligibility, make claims decisions, establish actual settlement or create financial postings. Verify the declared composition of these previously qualified child contracts: `batch_projection.rs`, `cancellation_reference.rs`, `cohort_projection.rs`, `execution_budget.rs`, `execution_plan.rs`, `incremental_projection.rs`, `partitioned_projection.rs`, `streaming_projection.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Qualified actuarial pure requests
   ↓
Src Execution interface composition
   ↓
Bounded reproducible execution
~~~

# Scalability

No semantic limit is imposed on valid execution records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by pinned run version, partition/seed and qualified original input order. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Bound calculation work, release partial state as explicit incomplete only; no business effects.

# Errors

Use typed BudgetExhausted / Cancelled / PrecisionLoss / NonConverged outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `request_ref`, `plan_ref`, `budget`, `scope`, `disposition`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Execution and result provenance (NotRun). Run two seeded financial-only aggregate projection partitions with exact disjoint cohorts and compare serialized outputs with serial reference. Interrupt one run at a checkpoint; do not infer complete coverage. Resume exact version/seed or return NotReproducible. An execution receipt is a calculation result, never Accounting recognition, underwriting or a paid benefit. For this module, compare closure over `batch_projection.rs`, `cancellation_reference.rs`, `cohort_projection.rs`, `execution_budget.rs`, `execution_plan.rs`, `incremental_projection.rs`, `partitioned_projection.rs`, `streaming_projection.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
