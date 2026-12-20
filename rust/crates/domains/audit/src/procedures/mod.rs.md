<!-- Src Procedures interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `procedure.rs`, `procedure_assignment.rs`, `procedure_definition.rs`, `procedure_exception.rs`, `procedure_execution.rs`, `procedure_objective.rs`, `procedure_registry.rs`, `procedure_result.rs`, `procedure_review.rs`, `procedure_scope.rs`. The pinned owner design declares `src/procedures/mod.rs` at line 995.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Keep each assertion separately evidenced. A planned, skipped or blocked procedure is not a pass. Reperformance uses pinned owner inputs and cannot mutate their operational records. Expose only the mapped child interfaces from this root: `methods/`, `procedure.rs`, `procedure_assignment.rs`, `procedure_definition.rs`, `procedure_exception.rs`, `procedure_execution.rs`, `procedure_objective.rs`, `procedure_registry.rs`, `procedure_result.rs`, `procedure_review.rs`, `procedure_scope.rs`, `programmes/`. Importing them does not create an engagement or grant authority. Verify the declared composition of these previously qualified child contracts: `procedure.rs`, `procedure_assignment.rs`, `procedure_definition.rs`, `procedure_exception.rs`, `procedure_execution.rs`, `procedure_objective.rs`, `procedure_registry.rs`, `procedure_result.rs`, `procedure_review.rs`, `procedure_scope.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved assertion definitions and audit evidence
   ↓
Src Procedures interface composition
   ↓
independently reviewable procedure outcomes
~~~

# Scalability

No semantic limit is imposed on eligible procedures module surface inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `NotRun`, `CriteriaUnavailable`, `InsufficientEvidence`, `ObservationMismatch`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `AssertionId`, `ProcedureId`, `ScriptRevision`, `PopulationRef`, `ObservedEvidence`, `Deviation`, `Outcome`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** NotRun. Trace one valid recorded item to a source for occurrence; that evidence alone cannot support population completeness. A required skipped procedure is NotRun. For this module, compare closure over `procedure.rs`, `procedure_assignment.rs`, `procedure_definition.rs`, `procedure_exception.rs`, `procedure_execution.rs`, `procedure_objective.rs`, `procedure_registry.rs`, `procedure_result.rs`, `procedure_review.rs`, `procedure_scope.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
