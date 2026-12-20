<!-- Src Internal Audit module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named internal audit module interfaces, including `audit_committee_communication.rs`, `audit_universe.rs`, `component_auditor_reference.rs`, `engagement_acceptance.rs`, `engagement_completion.rs`, `external_engagement.rs`, `external_evidence.rs`, `external_report_authorisation.rs`, `governance_assessment.rs`, `independence_assessment.rs`, `internal_audit_follow_up.rs`, `internal_audit_programme.rs`, `internal_control_assessment.rs`, `management_response.rs`, `risk_based_plan.rs`, `specialist_reference.rs`. The pinned owner design declares `src/internal_audit/mod.rs` at line 1820.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Pin engagement scope, objective, methods and authority before work starts. A caller-provided status or date cannot substitute for a qualified transition or authoritative recording time; changes preserve prior scope and outputs. Expose only the mapped child interfaces from this root: `audit_committee_communication.rs`, `audit_universe.rs`, `component_auditor_reference.rs`, `engagement_acceptance.rs`, `engagement_completion.rs`, `external_engagement.rs`, `external_evidence.rs`, `external_report_authorisation.rs`, `governance_assessment.rs`, `independence_assessment.rs`, `internal_audit_follow_up.rs`, `internal_audit_programme.rs`, `internal_control_assessment.rs`, `management_response.rs`, `risk_based_plan.rs`, `specialist_reference.rs`. Importing them does not create an engagement or grant authority. Expose each previously verified child interface only in its declared role: `audit_committee_communication.rs`, `audit_universe.rs`, `component_auditor_reference.rs`, `engagement_acceptance.rs`, `engagement_completion.rs`, `external_engagement.rs`, `external_evidence.rs`, `external_report_authorisation.rs`, `governance_assessment.rs`, `independence_assessment.rs`, `internal_audit_follow_up.rs`, `internal_audit_programme.rs`, `internal_control_assessment.rs`, `management_response.rs`, `risk_based_plan.rs`, `specialist_reference.rs`. Importing the group dispatches no work.

# Integration

~~~text
approved engagement mandate and scoped references
   ↓
Src Internal Audit module boundary
   ↓
approved engagement work programme
~~~

# Scalability

No semantic limit is imposed on eligible internal audit module surface inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `ScopeMismatch`, `TransitionDenied`, `CriteriaUnavailable`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `EngagementId`, `BookScope`, `Revision`, `CriteriaRef`, `EffectivePeriod`, `ApprovalRef`, `Status`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** NotRun. An engagement under scope E1 accepts no work from E2 even when the same display name exists. Closing with missing required review returns TransitionDenied; a separately approved scope revision retains E1 history. In a synthetic composition fixture, import each previously qualified child (`audit_committee_communication.rs`, `audit_universe.rs`, `component_auditor_reference.rs`, `engagement_acceptance.rs`, `engagement_completion.rs`, `external_engagement.rs`, `external_evidence.rs`, `external_report_authorisation.rs`, `governance_assessment.rs`, `independence_assessment.rs`, `internal_audit_follow_up.rs`, `internal_audit_programme.rs`, `internal_control_assessment.rs`, `management_response.rs`, `risk_based_plan.rs`, `specialist_reference.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
