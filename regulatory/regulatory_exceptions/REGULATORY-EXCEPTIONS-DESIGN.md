# Ownership

This file owns the proposed regulatory exceptions record contract and lifecycle for exact exception/deviation documentary requests, source and condition references, not applying or granting exception, bypassing constraints or waiving requirements. Exact proposed path: `regulatory/regulatory_exceptions/REGULATORY-EXCEPTIONS-DESIGN.md`; [pinned master line 36367](https://github.com/Benwellonedge28/Vimbai/blob/ad1ab92eba34d692aa4ab992876ee5d7a72c7b52/regulatory/REGULATORY-DESIGN.md#L36367). Register responsibility: Specify regulatory exceptions scope, data contract, lifecycle and integration boundaries. Canonical owner/reference: Regulatory governance (proposed). This is a design-only contract; governing decisions, implementation and runtime acceptance remain pending.

# Does not own

This file does not own the governing decision itself, operational domain state or enforcement mechanisms. Regulatory stores corporate requirement references only, not the Ledger, financial calculations, workflow engine, security or identity decisions, reference-data jurisdiction ownership, capabilities, customer funds or legal advice. Confidential evidence and personal records stay outside Git; classification: Internal; publish only approved nonconfidential content.

# Invariants

Design module owns only documentary record shapes and references. Lifecycle states `RequestRecorded`, `ReviewPending`, `ExternalDecisionRecorded` are distinct, never inferred from path presence or source status. Every transition is an independently supplied reference scoped to entity, activity and source edition; a governing outcome must remain pending until qualified legal/owner review. Corrections create a superseding revision without overwriting the original. Child catalogues own their specialist record shapes; this design owns their shared linkage, not parallel copies.

A source citation and legal effective period, recording time, entity/activity scope, independent review and approval references must be explicit and versioned. Missing or unresolved evidence is not permission or a legal verdict. An independently supplied external review reference may change documentary status only; no legal qualification, capability grant or release occurs.

# Integration

```text
independently supplied regulatory exceptions documentary references
   ↓
regulatory exceptions documentary lifecycle contract
   ↓
Compliance; Workflow; relevant domain owner documentary consumer
```

The documentary consumer receives a scoped versioned reference and coverage state, not an operational command, authority decision, live data or financial effect.

# Scalability

No semantic limit is imposed on regulatory exceptions category references and lifecycle record editions. Page immutable scoped snapshots within caller-set resource budgets; retain explicit coverage/continuation and unresolved references. Never silently truncate or turn a missing record into a complete result.

# Determinism

Within the declared entity/activity/jurisdiction scope, use ExceptionRecordRef, RequirementScopeRef, source and governing-document edition to distinguish historical/corrected records. Preserve separate legal-effective and recording timestamps and explicit predecessor/supersession linkage. Identical input edition and scope produce identical documentary classification; do not use wall-clock or display label to substitute review.

# Resource safety

Use safe Rust for any eventual reading implementations; bounded streaming, cancellation and least necessary metadata. Never embed personal, privileged or confidential underlying evidence, credentials, secret values or live operational records here; source evidence remains opaque and separately controlled. No external actions occur at this design boundary.

# Errors

Documentary findings: UnresolvedReviewReference, ScopeEditionConflict, InvalidDocumentState, MissingSupersessionLink, BudgetExceeded. Missing/source-conflicting information yields unresolved or incomplete coverage with original reference retained, never presumed authorization. Keep a prior reviewed edition immutable if a new reference is invalid.

# Serialization

Proposed versioned record extension: `ExceptionRecordRef`, `RequirementScopeRef`, `ExternalDecisionRef`, `ValidityEvidenceRef`. Common envelope: DocumentId, EntityScopeRef, ActivityScopeRef, JurisdictionRef, SourceRef, SourceEdition, EffectivePeriod, RecordedAt, ReviewRef, ApprovalRef, SupersedesRef, EvidenceStatus. These are opaque documentary references and typed status labels, not active permissions or data payloads. Preserve absent, explicit unknown and reviewed status separately; no lossy conversion.

# Testing

**Proposed acceptance, NotRun.** Exception X externally reviewed historical scope A; amended scope B has new request without decision. B remains pending, no continuation assumed.

Positive and negative assertions are limited to documentary scope, exact reference matching and explicit unresolved state. Source and approval references, versioning and rejection of unresolved references follow the register; no implicit authorization, runtime conformance or legal approval.
