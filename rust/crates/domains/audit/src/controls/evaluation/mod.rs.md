<!-- Src Controls Evaluation composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src controls evaluation module surface and declared child composition, including `compensating_control.rs`, `control_conclusion.rs`, `control_deviation.rs`, `control_reliance.rs`, `design_effectiveness.rs`, `implementation_assessment.rs`, `operating_effectiveness.rs`. The pinned owner design declares `src/controls/evaluation/mod.rs` at line 971.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Separate design, implementation and operating effectiveness; an empty sample, expired control evidence or a rule label cannot prove conformance. Regulatory, Compliance and Security owners retain authoritative rules and permissions. Expose only the mapped child interfaces from this root: `compensating_control.rs`, `control_conclusion.rs`, `control_deviation.rs`, `control_reliance.rs`, `design_effectiveness.rs`, `implementation_assessment.rs`, `operating_effectiveness.rs`. Importing them does not create an engagement or grant authority. Keep the previously verified interfaces `compensating_control.rs`, `control_conclusion.rs`, `control_deviation.rs`, `control_reliance.rs`, `design_effectiveness.rs`, `implementation_assessment.rs`, `operating_effectiveness.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
qualified control requirements and sampled operating records
   ↓
Src Controls Evaluation composition boundary
   ↓
recorded audit assessments
~~~

# Scalability

No semantic limit is imposed on eligible controls / evaluation module surface inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `RequirementUnknown`, `TestNotRun`, `EvidenceExpired`, `AssessmentIncomplete`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `ControlId`, `RequirementRef`, `Scope`, `TestRef`, `EvidenceRefs`, `PolicyEdition`, `Conclusion`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** NotRun. A control design is approved but no execution was observed in three specified periods. Design may be qualified; operating effectiveness remains untested, not Passed. Exercise the composition with the verified neighboring interfaces `compensating_control.rs`, `control_conclusion.rs`, `control_deviation.rs`, `control_reliance.rs`, `design_effectiveness.rs`, `implementation_assessment.rs`, `operating_effectiveness.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
