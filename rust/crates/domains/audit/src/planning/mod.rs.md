<!-- Src Planning module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named planning module interfaces, including `audit_plan.rs`, `audit_priority.rs`, `audit_strategy.rs`, `audit_universe.rs`, `entity_understanding.rs`, `industry_understanding.rs`, `plan_approval.rs`, `plan_revision.rs`, `planning_assumptions.rs`, `planning_context.rs`, `planning_review.rs`, `preliminary_assessment.rs`, `prior_audit_reference.rs`, `procedure_plan.rs`, `regulatory_understanding.rs`, `resource_plan.rs`, `sampling_plan_reference.rs`, `specialist_plan.rs`, `timetable.rs`. The pinned owner design declares `src/planning/mod.rs` at line 707.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Pin engagement scope, objective, methods and authority before work starts. A caller-provided status or date cannot substitute for a qualified transition or authoritative recording time; changes preserve prior scope and outputs. Expose only the mapped child interfaces from this root: `audit_plan.rs`, `audit_priority.rs`, `audit_strategy.rs`, `audit_universe.rs`, `entity_understanding.rs`, `industry_understanding.rs`, `plan_approval.rs`, `plan_revision.rs`, `planning_assumptions.rs`, `planning_context.rs`, `planning_review.rs`, `preliminary_assessment.rs`, `prior_audit_reference.rs`, `procedure_plan.rs`, `regulatory_understanding.rs`, `resource_plan.rs`, `sampling_plan_reference.rs`, `specialist_plan.rs`, `timetable.rs`. Importing them does not create an engagement or grant authority. Expose each previously verified child interface only in its declared role: `audit_plan.rs`, `audit_priority.rs`, `audit_strategy.rs`, `audit_universe.rs`, `entity_understanding.rs`, `industry_understanding.rs`, `plan_approval.rs`, `plan_revision.rs`, `planning_assumptions.rs`, `planning_context.rs`, `planning_review.rs`, `preliminary_assessment.rs`, `prior_audit_reference.rs`, `procedure_plan.rs`, `regulatory_understanding.rs`, `resource_plan.rs`, `sampling_plan_reference.rs`, `specialist_plan.rs`, `timetable.rs`. Importing the group dispatches no work.

# Integration

~~~text
approved engagement mandate and scoped references
   ↓
Src Planning module boundary
   ↓
approved engagement work programme
~~~

# Scalability

No semantic limit is imposed on eligible planning module surface inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `ScopeMismatch`, `TransitionDenied`, `CriteriaUnavailable`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `EngagementId`, `BookScope`, `Revision`, `CriteriaRef`, `EffectivePeriod`, `ApprovalRef`, `Status`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** NotRun. An engagement under scope E1 accepts no work from E2 even when the same display name exists. Closing with missing required review returns TransitionDenied; a separately approved scope revision retains E1 history. In a synthetic composition fixture, import each previously qualified child (`audit_plan.rs`, `audit_priority.rs`, `audit_strategy.rs`, `audit_universe.rs`, `entity_understanding.rs`, `industry_understanding.rs`, `plan_approval.rs`, `plan_revision.rs`, `planning_assumptions.rs`, `planning_context.rs`, `planning_review.rs`, `preliminary_assessment.rs`, `prior_audit_reference.rs`, `procedure_plan.rs`, `regulatory_understanding.rs`, `resource_plan.rs`, `sampling_plan_reference.rs`, `specialist_plan.rs`, `timetable.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
