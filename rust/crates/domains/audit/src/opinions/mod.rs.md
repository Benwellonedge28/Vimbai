<!-- Src Opinions interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `evidence_limitation.rs`, `materiality_reference.rs`, `opinion.rs`, `opinion_applicability.rs`, `opinion_basis.rs`, `opinion_type.rs`, `pervasiveness_assessment.rs`. The pinned owner design declares `src/opinions/mod.rs` at line 2619.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Pin the evidence and review revision. Draft, review, approval, issue and amendment are distinct; an opinion does not itself post, certify untested systems or suppress an unresolved limitation. Expose only the mapped child interfaces from this root: `additional_matters/`, `evidence_limitation.rs`, `financial_statement/`, `issuance/`, `materiality_reference.rs`, `opinion.rs`, `opinion_applicability.rs`, `opinion_basis.rs`, `opinion_type.rs`, `pervasiveness_assessment.rs`. Importing them does not create an engagement or grant authority. Verify the declared composition of these previously qualified child contracts: `evidence_limitation.rs`, `materiality_reference.rs`, `opinion.rs`, `opinion_applicability.rs`, `opinion_basis.rs`, `opinion_type.rs`, `pervasiveness_assessment.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
reviewed evidence and approved methodologies
   ↓
Src Opinions interface composition
   ↓
authorized opinion issuer
~~~

# Scalability

No semantic limit is imposed on eligible opinions module surface inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `ReviewMissing`, `ConclusionBlocked`, `ApprovalStale`, `LimitationUnresolved`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `ConclusionId`, `EngagementRevision`, `LimitationRef`, `ReviewerId`, `ApprovalRef`, `Edition`, `Status`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** NotRun. Approve edition R1, append materially different evidence for R2 and attempt issuance. R1 cannot approve R2; the draft stays blocked until qualified review. For this module, compare closure over `evidence_limitation.rs`, `materiality_reference.rs`, `opinion.rs`, `opinion_applicability.rs`, `opinion_basis.rs`, `opinion_type.rs`, `pervasiveness_assessment.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
