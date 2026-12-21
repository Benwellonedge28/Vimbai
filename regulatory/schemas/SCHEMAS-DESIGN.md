# Ownership

This file owns versioned record shapes architecture, versioned documentary interfaces and lifecycle. The design describes producer inputs, owner-local record shapes, review lifecycle and consumer-facing read results. It does not implement any service. Exact inventory: [master line 37313](https://github.com/Benwellonedge28/Vimbai/blob/ad1ab92eba34d692aa4ab992876ee5d7a72c7b52/regulatory/REGULATORY-DESIGN.md#L37313); [register row 6497](https://github.com/Benwellonedge28/Vimbai/blob/ad1ab92eba34d692aa4ab992876ee5d7a72c7b52/regulatory/register/Vimbai-regulatory-file-register.part-04.csv#L6497). Register: Specify schemas scope, data contract, lifecycle and integration boundaries. Proposed owner: Regulatory governance (proposed).

# Does not own

This file does not own legal determinations, legal advice, actual licensing, permissions, policy execution, Compliance/Identity/Security decisions, financial operations, customer data, ledger or runtime authority. Consumer: Compliance; Workflow; relevant domain owner. Existing owner records are referenced, not recreated.

# Invariants

The family has separate source, scope, revision, recorded cut and reviewed observation; new versions never silently rewrite old evidence. Two schema versions define different required fields; same document label not interchangeable.

Input and output roles: `SchemaRef`, `Version`, `RecordType`, `ValidationReviewRef`. These are conceptual record roles only. Required unresolved references stay explicitly incomplete; supplied source, review, approval and supersession observations remain independent. The pinned schema `regulatory/schemas/schemas.schema.json` declares required properties `id`, `revision`, `status`, `source_refs`, `entity_ref`, `jurisdiction_refs`, `recorded_at`, `effective_from`, `effective_until`, `evidence_refs`, `approval_ref`, `schema_refs`. Its documented shape is authoritative for present serialization fields; conceptual roles below are not new fields or schema changes. Shape validity is not legal qualification. Exact immediate documented subdirectories: `authorisation/README.md`, `certification/README.md`, `evidence/README.md`, `exemption/README.md`, `jurisdiction/README.md`, `legal_entity_reference/README.md`, `legislation/README.md`, `licence/README.md`, `obligation/README.md`, `registration/README.md`, `regulatory_change/README.md`, `regulatory_conflict/README.md`, `regulatory_determination/README.md`, `regulatory_incident/README.md`, `regulatory_manifest/README.md`, `regulatory_threshold/README.md`, `schema_compatibility/README.md`.

# Integration

```text
versioned schemas source descriptors plus supplied review references
    ↓
schemas SCHEMAS-DESIGN.md
    ↓
independently attributable review and coverage records
```

# Scalability

No semantic limit is imposed on eligible schemas references, source editions or records. Use explicit scoped caller budgets for pages, bytes and record traversal. A canceled or truncated documentary review reports coverage and continuation rather than a false complete status.

# Determinism

Fix source edition, recorded/effective cut, entity and activity scope, and stable original identifiers. Sort equally scoped references consistently; conflicting versions and unknown references remain distinct rather than using encounter order or display label.

# Resource safety

Future implementation uses safe bounded processing and scoped temporary resources. Never include confidential evidence, credentials or underlying personal data in Git or public projections. Classification: Internal; publish only approved nonconfidential content. No external submissions, contacts, operational security work or financial effects are permitted by this document.

# Errors

Distinguish malformed documentary shape, unresolved source/target reference, conflicting identity or edition, incomplete coverage, unavailable review evidence and caller budget exhaustion. Retain the relevant scope and original identifier; do not turn unknown into permission or legal conclusions.

# Serialization

Version the record shape and preserve the named roles, source and review pointers, canonical namespace, recorded/effective cut and explicit status coverage. Missing, redacted, null and explicit zero remain distinct. The proposed roles are descriptive and introduce no active schema. The pinned schema `regulatory/schemas/schemas.schema.json` declares required properties `id`, `revision`, `status`, `source_refs`, `entity_ref`, `jurisdiction_refs`, `recorded_at`, `effective_from`, `effective_until`, `evidence_refs`, `approval_ref`, `schema_refs`. Its documented shape is authoritative for present serialization fields; conceptual roles below are not new fields or schema changes. Shape validity is not legal qualification.

# Testing

Proposed isolated acceptance (NotRun): Architecture boundary: Two schema versions define different required fields; same document label not interchangeable. Compare owner-source linkages and immutable historical editions, including a missing mandatory reference.

Verify exact source and entity/activity scope, preserve predecessor references, and confirm the review result is not a grant, legal determination or owner-state mutation. Register acceptance requirements: Versioned; source and approval references; reject unresolved references; no implicit authorization. Neither test execution nor owner approval is claimed.
