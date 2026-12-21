# Ownership

This file owns source and change observation catalogue architecture, versioned documentary interfaces and lifecycle. The design describes producer inputs, owner-local record shapes, review lifecycle and consumer-facing read results. It does not implement any service. Exact inventory: [master line 36597](https://github.com/Benwellonedge28/Vimbai/blob/ad1ab92eba34d692aa4ab992876ee5d7a72c7b52/regulatory/REGULATORY-DESIGN.md#L36597); [register row 5871](https://github.com/Benwellonedge28/Vimbai/blob/ad1ab92eba34d692aa4ab992876ee5d7a72c7b52/regulatory/register/Vimbai-regulatory-file-register.part-04.csv#L5871). Register: Specify regulatory intelligence scope, data contract, lifecycle and integration boundaries. Proposed owner: Regulatory governance (proposed).

# Does not own

This file does not own legal determinations, legal advice, actual licensing, permissions, policy execution, Compliance/Identity/Security decisions, financial operations, customer data, ledger or runtime authority. Consumer: Intelligence; Integrations. Existing owner records are referenced, not recreated.

# Invariants

The family has separate source, scope, revision, recorded cut and reviewed observation; new versions never silently rewrite old evidence. Proposal P and later enacted source E have same title but differing provenance; keep distinct without current legal view.

Input and output roles: `SourceRef`, `PublicationEdition`, `ChangeRef`, `ReviewRef`. These are conceptual record roles only. Required unresolved references stay explicitly incomplete; supplied source, review, approval and supersession observations remain independent.  Exact immediate documented subdirectories: `change_detection/README.md`, `change_notifications/README.md`, `consultations/README.md`, `enacted_legislation/README.md`, `impact_assessments/README.md`, `monitoring/README.md`, `proposed_legislation/README.md`, `source_registry/README.md`, `transition_periods/README.md`.

# Integration

```text
versioned regulatory intelligence source descriptors plus supplied review references
    ↓
regulatory_intelligence REGULATORY-INTELLIGENCE-DESIGN.md
    ↓
independently attributable review and coverage records
```

# Scalability

No semantic limit is imposed on eligible regulatory intelligence references, source editions or records. Use explicit scoped caller budgets for pages, bytes and record traversal. A canceled or truncated documentary review reports coverage and continuation rather than a false complete status.

# Determinism

Fix source edition, recorded/effective cut, entity and activity scope, and stable original identifiers. Sort equally scoped references consistently; conflicting versions and unknown references remain distinct rather than using encounter order or display label.

# Resource safety

Future implementation uses safe bounded processing and scoped temporary resources. Never include confidential evidence, credentials or underlying personal data in Git or public projections. Classification: Internal; publish only approved nonconfidential content. No external submissions, contacts, operational security work or financial effects are permitted by this document.

# Errors

Distinguish malformed documentary shape, unresolved source/target reference, conflicting identity or edition, incomplete coverage, unavailable review evidence and caller budget exhaustion. Retain the relevant scope and original identifier; do not turn unknown into permission or legal conclusions.

# Serialization

Version the record shape and preserve the named roles, source and review pointers, canonical namespace, recorded/effective cut and explicit status coverage. Missing, redacted, null and explicit zero remain distinct. The proposed roles are descriptive and introduce no active schema.

# Testing

Proposed isolated acceptance (NotRun): Architecture boundary: Proposal P and later enacted source E have same title but differing provenance; keep distinct without current legal view. Compare owner-source linkages and immutable historical editions, including a missing mandatory reference.

Verify exact source and entity/activity scope, preserve predecessor references, and confirm the review result is not a grant, legal determination or owner-state mutation. Register acceptance requirements: Versioned; source and approval references; reject unresolved references; no implicit authorization. Neither test execution nor owner approval is claimed.

## Canonical alias reconciliation — approved documentation-only mapping (Batch 133)

This supplement preserves every preceding byte and every existing owning responsibility. The register names a canonical family for each legacy item but its exact referenced child path is absent from both the pinned tree and the proposed inventory. For documentary design only, resolve each responsibility to the existing canonical family document below, via the named section. On 21 December 2026 the repository owner explicitly approved these 32 legacy-to-canonical documentation mappings. This closes only the documentary alias disposition; it is not approval to import or merge this ZIP, not a new implementation module, duplicate registry, authority grant, or reviewed legal determination. Do not create the obsolete alias or missing child path solely to satisfy file count. All existing active code, data and configurations remain unchanged.

Canonical target: regulatory/regulatory_intelligence/REGULATORY-INTELLIGENCE-DESIGN.md. Candidate 131 predecessor SHA-256: 8ab66bb4fb6cb2a16570f842e16a7575aa9a530eff2dc78ebde155c1c7cee3da. Pinned draft commit: ad1ab92eba34d692aa4ab992876ee5d7a72c7b52.

Every view references existing canonical identities, an explicit scope and source/review revision. Page by stable identity within caller budgets; report incomplete coverage and conflicting references without default permission. An absent predecessor, mismatched scope, unknown source, or unresolved review remains an unresolved documentary reference. No actual permission, activation, review decision, legal determination or runtime action is produced here. Proposed cases below are NotRun.

### alias-reconciliation-1

- Original register path: `regulatory/regulatory_updates/REGULATORY-UPDATES-DESIGN.md` (master line 37283).
- Dangling recorded canonical reference: `regulatory/regulatory_intelligence/REGULATORY-UPDATES-DESIGN.md` (absent at pin and from inventory).
- Approved canonical documentary role (documentation only): Unify observation of regulatory source changes under Regulatory Intelligence, not promulgation or operational activation.
- Integration consumer (register): Compliance; Workflow; relevant domain owner.
- Logical reference fields: SourceRef, publication edition, ChangeRef, ReviewRef. These are descriptive roles, not a new schema.
- Proposed acceptance (NotRun): Same old and canonical family names resolve to one change observation identity.

### alias-reconciliation-2

- Original register path: `regulatory/regulatory_updates/amendments/README.md` (master line 37285).
- Dangling recorded canonical reference: `regulatory/regulatory_intelligence/amendments/README.md` (absent at pin and from inventory).
- Approved canonical documentary role (documentation only): Reference reviewed amendment source and predecessor publication relationship without legal interpretation.
- Integration consumer (register): Compliance; Workflow; relevant domain owner.
- Logical reference fields: SourceRef, predecessor edition, amendment ref, review state. These are descriptive roles, not a new schema.
- Proposed acceptance (NotRun): Equal publication titles with distinct editions retain separate provenance.

### alias-reconciliation-3

- Original register path: `regulatory/regulatory_updates/effective_dates/README.md` (master line 37289).
- Dangling recorded canonical reference: `regulatory/regulatory_intelligence/effective_dates/README.md` (absent at pin and from inventory).
- Approved canonical documentary role (documentation only): Preserve independently supplied effective-date references distinct from recorded and publication times, not inference from current time.
- Integration consumer (register): Compliance; Workflow; relevant domain owner.
- Logical reference fields: SourceRef, publication ref, effective-date evidence, recorded time. These are descriptive roles, not a new schema.
- Proposed acceptance (NotRun): Missing effective-date evidence must not be derived from publication timestamp.

