# Ownership

This file owns the navigation, scope and owner boundary of external certification-document families; distinct scope, certificate identity, reviews, renewal, expiry and evidence references only. Exact proposed path: `regulatory/certifications/README.md`; [pinned master line 48](https://github.com/Benwellonedge28/Vimbai/blob/ad1ab92eba34d692aa4ab992876ee5d7a72c7b52/regulatory/REGULATORY-DESIGN.md#L48). Register responsibility: Define scope, owner and boundaries for certifications. Canonical owner/reference: Regulatory governance (proposed). This is a design-only contract; governing decisions, implementation and runtime acceptance remain pending.

# Does not own

This file does not own the governing decision itself, operational domain state or enforcement mechanisms. Regulatory stores corporate requirement references only, not the Ledger, financial calculations, workflow engine, security or identity decisions, reference-data jurisdiction ownership, capabilities, customer funds or legal advice. Confidential evidence and personal records stay outside Git; classification: Internal; publish only approved nonconfidential content.

# Invariants

This scope index describes categories and exact local owning designs: accessibility, assurance, business continuity, cloud, cryptography, electronic invoicing, fiscalisation, independent assurance, information security, privacy, quality, quality management, renewals, scope, software, verification. The scope catalogue enumerates record kinds without reimplementing their normative state or creating a directory-based qualification. Distinct categories retain their own stable source references and scope; cross-category questions stay unresolved until the appropriate owner reviews each. See the same-directory design for the proposed lifecycle rather than reproducing it here.

A source citation and legal effective period, recording time, entity/activity scope, independent review and approval references must be explicit and versioned. Missing or unresolved evidence is not permission or a legal verdict. A catalogue entry or missing category does not establish a governing decision.

# Integration

```text
independently supplied certifications documentary references
   ↓
certifications category scope catalogue
   ↓
Compliance; Workflow; relevant domain owner documentary consumer
```

The documentary consumer receives a scoped versioned reference and coverage state, not an operational command, authority decision, live data or financial effect.

# Scalability

No semantic limit is imposed on certifications category references and lifecycle record editions. Page immutable scoped snapshots within caller-set resource budgets; retain explicit coverage/continuation and unresolved references. Never silently truncate or turn a missing record into a complete result.

# Determinism

Within the declared entity/activity/jurisdiction scope, use CertificationKindRef, AssessedScopeRef, source and governing-document edition to distinguish historical/corrected records. Preserve separate legal-effective and recording timestamps and explicit predecessor/supersession linkage. Identical input edition and scope produce identical documentary classification; do not use wall-clock or display label to substitute review.

# Resource safety

Use safe Rust for any eventual reading implementations; bounded streaming, cancellation and least necessary metadata. Never embed personal, privileged or confidential underlying evidence, credentials, secret values or live operational records here; source evidence remains opaque and separately controlled. No external actions occur at this design boundary.

# Errors

Documentary findings: UnknownCategory, AmbiguousCategoryScope, MissingOwnerReference, BudgetExceeded. Missing/source-conflicting information yields unresolved or incomplete coverage with original reference retained, never presumed authorization. Keep a prior reviewed edition immutable if a new reference is invalid.

# Serialization

Proposed versioned record extension: `CertificationKindRef`, `AssessedScopeRef`, `ProductEdition`, `EvidenceRef`. Common envelope: DocumentId, EntityScopeRef, ActivityScopeRef, JurisdictionRef, SourceRef, SourceEdition, EffectivePeriod, RecordedAt, ReviewRef, ApprovalRef, SupersedesRef, EvidenceStatus. These are opaque documentary references and typed status labels, not active permissions or data payloads. Preserve absent, explicit unknown and reviewed status separately; no lossy conversion.

# Testing

**Proposed acceptance, NotRun.** One cloud certificate reference and one software certificate reference use same label; registry lists separate certificate kinds, no compliance claim.

Positive and negative assertions are limited to documentary scope, exact reference matching and explicit unresolved state. Source and approval references, versioning and rejection of unresolved references follow the register; no implicit authorization, runtime conformance or legal approval.
