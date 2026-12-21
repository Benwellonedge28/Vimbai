<!-- Src Group Audit module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named group audit module interfaces, including `component_auditor.rs`, `component_evidence.rs`, `component_instruction.rs`, `component_materiality.rs`, `component_reference.rs`, `component_scope.rs`, `component_significance.rs`, `consolidation_assessment.rs`, `group_conclusion.rs`, `group_engagement.rs`, `group_review.rs`, `group_structure_reference.rs`, `intercompany_assessment.rs`. The pinned owner design declares `src/group_audit/mod.rs` at line 2336.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Pin engagement scope, objective, methods and authority before work starts. A caller-provided status or date cannot substitute for a qualified transition or authoritative recording time; changes preserve prior scope and outputs. Expose only the mapped child interfaces from this root: `component_auditor.rs`, `component_evidence.rs`, `component_instruction.rs`, `component_materiality.rs`, `component_reference.rs`, `component_scope.rs`, `component_significance.rs`, `consolidation_assessment.rs`, `group_conclusion.rs`, `group_engagement.rs`, `group_review.rs`, `group_structure_reference.rs`, `intercompany_assessment.rs`. Importing them does not create an engagement or grant authority. Expose each previously verified child interface only in its declared role: `component_auditor.rs`, `component_evidence.rs`, `component_instruction.rs`, `component_materiality.rs`, `component_reference.rs`, `component_scope.rs`, `component_significance.rs`, `consolidation_assessment.rs`, `group_conclusion.rs`, `group_engagement.rs`, `group_review.rs`, `group_structure_reference.rs`, `intercompany_assessment.rs`. Importing the group dispatches no work.

# Integration

~~~text
approved engagement mandate and scoped references
   ↓
Src Group Audit module boundary
   ↓
approved engagement work programme
~~~

# Scalability

No semantic limit is imposed on eligible group audit module surface inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `ScopeMismatch`, `TransitionDenied`, `CriteriaUnavailable`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `EngagementId`, `BookScope`, `Revision`, `CriteriaRef`, `EffectivePeriod`, `ApprovalRef`, `Status`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** NotRun. An engagement under scope E1 accepts no work from E2 even when the same display name exists. Closing with missing required review returns TransitionDenied; a separately approved scope revision retains E1 history. In a synthetic composition fixture, import each previously qualified child (`component_auditor.rs`, `component_evidence.rs`, `component_instruction.rs`, `component_materiality.rs`, `component_reference.rs`, `component_scope.rs`, `component_significance.rs`, `consolidation_assessment.rs`, `group_conclusion.rs`, `group_engagement.rs`, `group_review.rs`, `group_structure_reference.rs`, `intercompany_assessment.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
