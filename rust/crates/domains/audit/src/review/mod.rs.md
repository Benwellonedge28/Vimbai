<!-- Src Review module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named review module interfaces, including `conclusion_review.rs`, `consultation_reference.rs`, `difference_of_opinion.rs`, `engagement_quality_review.rs`, `evidence_review.rs`, `finding_review.rs`, `procedure_review.rs`, `quality_deficiency.rs`, `quality_evidence.rs`, `quality_inspection.rs`, `quality_monitoring.rs`, `quality_objective.rs`, `quality_remediation.rs`, `quality_response.rs`, `quality_risk_reference.rs`, `review_assignment.rs`, `review_note.rs`, `review_request.rs`, `review_resolution.rs`, `review_signoff.rs`, `reviewer_independence.rs`, `root_cause_assessment.rs`, `working_paper_review.rs`. The pinned owner design declares `src/review/mod.rs` at line 2773.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Pin the evidence and review revision. Draft, review, approval, issue and amendment are distinct; an opinion does not itself post, certify untested systems or suppress an unresolved limitation. Expose only the mapped child interfaces from this root: `conclusion_review.rs`, `consultation_reference.rs`, `difference_of_opinion.rs`, `engagement_quality_review.rs`, `evidence_review.rs`, `finding_review.rs`, `procedure_review.rs`, `quality_deficiency.rs`, `quality_evidence.rs`, `quality_inspection.rs`, `quality_monitoring.rs`, `quality_objective.rs`, `quality_remediation.rs`, `quality_response.rs`, `quality_risk_reference.rs`, `review_assignment.rs`, `review_note.rs`, `review_request.rs`, `review_resolution.rs`, `review_signoff.rs`, `reviewer_independence.rs`, `root_cause_assessment.rs`, `working_paper_review.rs`. Importing them does not create an engagement or grant authority. Expose each previously verified child interface only in its declared role: `conclusion_review.rs`, `consultation_reference.rs`, `difference_of_opinion.rs`, `engagement_quality_review.rs`, `evidence_review.rs`, `finding_review.rs`, `procedure_review.rs`, `quality_deficiency.rs`, `quality_evidence.rs`, `quality_inspection.rs`, `quality_monitoring.rs`, `quality_objective.rs`, `quality_remediation.rs`, `quality_response.rs`, `quality_risk_reference.rs`, `review_assignment.rs`, `review_note.rs`, `review_request.rs`, `review_resolution.rs`, `review_signoff.rs`, `reviewer_independence.rs`, `root_cause_assessment.rs`, `working_paper_review.rs`. Importing the group dispatches no work.

# Integration

~~~text
reviewed evidence and approved methodologies
   ↓
Src Review module boundary
   ↓
authorized opinion issuer
~~~

# Scalability

No semantic limit is imposed on eligible review module surface inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `ReviewMissing`, `ConclusionBlocked`, `ApprovalStale`, `LimitationUnresolved`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `ConclusionId`, `EngagementRevision`, `LimitationRef`, `ReviewerId`, `ApprovalRef`, `Edition`, `Status`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** NotRun. Approve edition R1, append materially different evidence for R2 and attempt issuance. R1 cannot approve R2; the draft stays blocked until qualified review. In a synthetic composition fixture, import each previously qualified child (`conclusion_review.rs`, `consultation_reference.rs`, `difference_of_opinion.rs`, `engagement_quality_review.rs`, `evidence_review.rs`, `finding_review.rs`, `procedure_review.rs`, `quality_deficiency.rs`, `quality_evidence.rs`, `quality_inspection.rs`, `quality_monitoring.rs`, `quality_objective.rs`, `quality_remediation.rs`, `quality_response.rs`, `quality_risk_reference.rs`, `review_assignment.rs`, `review_note.rs`, `review_request.rs`, `review_resolution.rs`, `review_signoff.rs`, `reviewer_independence.rs`, `root_cause_assessment.rs`, `working_paper_review.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
