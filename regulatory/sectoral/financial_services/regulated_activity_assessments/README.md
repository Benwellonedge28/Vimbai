# Ownership

This file owns the proposed regulated activity assessments documentary requirement and reference boundary within sectoral. Exact proposed path: `regulatory/sectoral/financial_services/regulated_activity_assessments/README.md`; [pinned master line 37438](https://github.com/Benwellonedge28/Vimbai/blob/ad1ab92eba34d692aa4ab992876ee5d7a72c7b52/regulatory/REGULATORY-DESIGN.md#L37438). Register responsibility: Define scope, owner and boundaries for regulated activity assessments. Canonical owner/reference: Regulatory governance (proposed). This is a design-only contract; governing decisions, implementation and runtime acceptance remain pending.

# Does not own

This file does not own independent governing decisions, operational state, actual external requests or authorizations. Regulatory stores corporate requirement references only, not the Ledger, financial calculations, workflow engine, security or identity decisions, reference-data jurisdiction ownership, capabilities, customer funds or legal advice. Confidential evidence and personal records stay outside Git; classification: Internal; publish only approved nonconfidential content.

# Invariants

A proposed service label is input to externally reviewed classification only; keep scope, evidence and reviewer outcome separate; reject unstated legal conclusion.

A source citation and legal effective period, recording time, entity/activity scope, independent review and approval references must be explicit and versioned. Missing or unresolved evidence is not permission or a legal verdict. The issue stays documented for qualified review; no actual operation or legal status inferred.

# Integration

```text
supplied regulated activity assessments source and review-document references
   ↓
regulated activity assessments documentary reference catalogue
   ↓
Compliance; Workflow; relevant domain owner documentary consumer
```

The documentary consumer receives a scoped versioned reference and coverage state, not an operational command, authority decision, live data or financial effect.

# Scalability

No semantic limit is imposed on regulated activity assessments records, source editions and review references. Page immutable scoped snapshots within caller-set resource budgets; retain explicit coverage/continuation and unresolved references. Never silently truncate or turn a missing record into a complete result.

# Determinism

Within the declared entity/activity/jurisdiction scope, use ActivityDescriptionRef, AssessmentEdition, source and governing-document edition to distinguish historical/corrected records. Preserve separate legal-effective and recording timestamps and explicit predecessor/supersession linkage. Identical input edition and scope produce identical documentary classification; do not use wall-clock or display label to substitute review.

# Resource safety

Use safe Rust for any eventual reading implementations; bounded streaming, cancellation and least necessary metadata. Never embed personal, privileged or confidential underlying evidence, credentials, secret values or live operational records here; source evidence remains opaque and separately controlled. No external actions occur at this design boundary.

# Errors

Documentary findings: MissingActivityDescriptionRef, ScopeRevisionConflict, ReviewUnresolved, BudgetExceeded. Missing/source-conflicting information yields unresolved or incomplete coverage with original reference retained, never presumed authorization. Keep a prior reviewed edition immutable if a new reference is invalid.

# Serialization

Proposed versioned record extension: `ActivityDescriptionRef`, `AssessmentEdition`, `LegalReviewRef`. Common envelope: DocumentId, EntityScopeRef, ActivityScopeRef, JurisdictionRef, SourceRef, SourceEdition, EffectivePeriod, RecordedAt, ReviewRef, ApprovalRef, SupersedesRef, EvidenceStatus. These are opaque documentary references and typed status labels, not active permissions or data payloads. Preserve absent, explicit unknown and reviewed status separately; no lossy conversion.

# Testing

**Proposed acceptance, NotRun.** Two editions of fictional service scope differ; older reviewed record retained, newer has no review. Newer remains unresolved.

Positive and negative assertions are limited to documentary scope, exact reference matching and explicit unresolved state. Source and approval references, versioning and rejection of unresolved references follow the register; no implicit authorization, runtime conformance or legal approval.
