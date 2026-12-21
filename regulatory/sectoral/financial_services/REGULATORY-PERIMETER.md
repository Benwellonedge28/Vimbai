# Ownership

This file owns the normative proposed documentary perimeter contract for financial-service descriptions; classification, role, lifecycle and exact independently reviewed scope linkage. Exact proposed path: `regulatory/sectoral/financial_services/REGULATORY-PERIMETER.md`; [pinned master line 37390](https://github.com/Benwellonedge28/Vimbai/blob/ad1ab92eba34d692aa4ab992876ee5d7a72c7b52/regulatory/REGULATORY-DESIGN.md#L37390). Register responsibility: Normative scope, lifecycle, ownership and acceptance requirements. Canonical owner/reference: Regulatory governance (proposed). This is a design-only contract; governing decisions, implementation and runtime acceptance remain pending.

# Does not own

This file does not own payment initiation, customer-fund custody, advisory service, legal status determination or permission. Regulatory stores corporate requirement references only, not the Ledger, financial calculations, workflow engine, security or identity decisions, reference-data jurisdiction ownership, capabilities, customer funds or legal advice. Confidential evidence and personal records stay outside Git; classification: Internal; publish only approved nonconfidential content.

# Invariants

Keep proposed descriptive service, external assessment and externally recorded determination separate; record information-only and regulated-service proposals as different declared scope records, never infer legal classification or enable an actual service. Revisions affecting service role require separately reviewed determination references; older scope and source remain unchanged. The regulatory_perimeter family owns cross-sector determination references; this financial-services document binds only sector-specific context, not duplicate legal determinations.

A source citation and legal effective period, recording time, entity/activity scope, independent review and approval references must be explicit and versioned. Missing or unresolved evidence is not permission or a legal verdict. The recorded external determination is a reference, never legal advice or a grant.

# Integration

```text
externally reviewed financial-service scope document
   ↓
financial-services perimeter documentary contract
   ↓
Compliance; Workflow; relevant domain owner documentary consumer
```

The documentary consumer receives a scoped versioned reference and coverage state, not an operational command, authority decision, live data or financial effect.

# Scalability

No semantic limit is imposed on service descriptions, scope revisions and assessment reference records. Page immutable scoped snapshots within caller-set resource budgets; retain explicit coverage/continuation and unresolved references. Never silently truncate or turn a missing record into a complete result.

# Determinism

Within the declared entity/activity/jurisdiction scope, use ActivityRoleRef, FinancialServiceScope, source and governing-document edition to distinguish historical/corrected records. Preserve separate legal-effective and recording timestamps and explicit predecessor/supersession linkage. Identical input edition and scope produce identical documentary classification; do not use wall-clock or display label to substitute review.

# Resource safety

Use safe Rust for any eventual reading implementations; bounded streaming, cancellation and least necessary metadata. Never embed personal, privileged or confidential underlying evidence, credentials, secret values or live operational records here; source evidence remains opaque and separately controlled. No external actions occur at this design boundary.

# Errors

Documentary findings: UnknownActivityRole, UnresolvedDetermination, ScopeRevisionConflict, BudgetExceeded. Missing/source-conflicting information yields unresolved or incomplete coverage with original reference retained, never presumed authorization. Keep a prior reviewed edition immutable if a new reference is invalid.

# Serialization

Proposed versioned record extension: `ActivityRoleRef`, `FinancialServiceScope`, `ExternalDeterminationRef`, `ReviewEdition`. Common envelope: DocumentId, EntityScopeRef, ActivityScopeRef, JurisdictionRef, SourceRef, SourceEdition, EffectivePeriod, RecordedAt, ReviewRef, ApprovalRef, SupersedesRef, EvidenceStatus. These are opaque documentary references and typed status labels, not active permissions or data payloads. Preserve absent, explicit unknown and reviewed status separately; no lossy conversion.

# Testing

**Proposed acceptance, NotRun.** Synthetic service S1 edition A describes accounting software information, and S1 edition B adds payment initiation description. A has an external scope-review reference, B no determination. Reader returns A historical, B unresolved, no customer funds, licence or service activation.

Positive and negative assertions are limited to documentary scope, exact reference matching and explicit unresolved state. Source and approval references, versioning and rejection of unresolved references follow the register; no implicit authorization, runtime conformance or legal approval.
