## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Places of subjects in categories.

<!-- Src Assignments interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `assignment.rs`, `assignment_context.rs`, `assignment_method.rs`, `assignment_revision.rs`, `assignment_source.rs`, `assignment_status.rs`, `confidence.rs`, `effective_period.rs`, `evidence_reference.rs`, `subject_reference.rs`, `supersession.rs`, `validation.rs`. The pinned owner design declares `src/assignments/mod.rs` at line 513.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

One-to-many or inexact mappings require explicit relationship and completeness. Hierarchy stages cannot double-count a member or make an inferred classification authoritative. Expose only the applicable mapped interfaces: `assignment.rs`, `assignment_context.rs`, `assignment_method.rs`, `assignment_revision.rs`, `assignment_source.rs`, `assignment_status.rs`, `confidence.rs`, `effective_period.rs`, `evidence_reference.rs`, `subject_reference.rs`, `supersession.rs`, `validation.rs`. Importing a module does not adopt a rule or change canonical records. Verify the declared composition of these previously qualified child contracts: `assignment.rs`, `assignment_context.rs`, `assignment_method.rs`, `assignment_revision.rs`, `assignment_source.rs`, `assignment_status.rs`, `confidence.rs`, `effective_period.rs`, `evidence_reference.rs`, `subject_reference.rs`, `supersession.rs`, `validation.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified source categories and approved crosswalk
   ↓
Src Assignments interface composition
   ↓
classification consumers and review
~~~

# Scalability

No semantic limit is imposed on eligible assignments module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MappingIncomplete`, `CycleDetected`, `NonEquivalent`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_code`, `target_code`, `mapping_revision`, `relationship_kind`, `coverage`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. One source maps to two targets without allocation weights. Keep an unresolved mapping and do not duplicate its amount in target rollups. For this module, compare closure over `assignment.rs`, `assignment_context.rs`, `assignment_method.rs`, `assignment_revision.rs`, `assignment_source.rs`, `assignment_status.rs`, `confidence.rs`, `effective_period.rs`, `evidence_reference.rs`, `subject_reference.rs`, `supersession.rs`, `validation.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
