# Ownership

This file owns non-authorizing capability descriptors architecture, versioned documentary interfaces and lifecycle. The design describes producer inputs, owner-local record shapes, review lifecycle and consumer-facing read results. It does not implement any service. Exact inventory: [master line 35983](https://github.com/Benwellonedge28/Vimbai/blob/ad1ab92eba34d692aa4ab992876ee5d7a72c7b52/regulatory/REGULATORY-DESIGN.md#L35983); [register row 5342](https://github.com/Benwellonedge28/Vimbai/blob/ad1ab92eba34d692aa4ab992876ee5d7a72c7b52/regulatory/register/Vimbai-regulatory-file-register.part-04.csv#L5342). Register: Specify regulatory capabilities scope, data contract, lifecycle and integration boundaries. Proposed owner: Regulatory governance (proposed).

# Does not own

This file does not own legal determinations, legal advice, actual licensing, permissions, policy execution, Compliance/Identity/Security decisions, financial operations, customer data, ledger or runtime authority. Consumer: Capabilities; Reference Data. Existing owner records are referenced, not recreated.

# Invariants

The family has separate source, scope, revision, recorded cut and reviewed observation; new versions never silently rewrite old evidence. Two feature records share display name but distinct scope, one missing owner review; not activation.

Input and output roles: `FeatureRef`, `RequirementRef`, `ManifestRef`, `OwnerReviewRef`. These are conceptual record roles only. Required unresolved references stay explicitly incomplete; supplied source, review, approval and supersession observations remain independent.  Exact immediate documented subdirectories: `activation_manifests/README.md`, `authorisation_verification/README.md`, `certification_dependencies/README.md`, `conditions/README.md`, `deployment_permissions/README.md`, `emergency_restrictions/README.md`, `feature_references/README.md`, `jurisdiction_permissions/README.md`, `licence_dependencies/README.md`, `offline_permissions/README.md`, `restrictions/README.md`.

# Integration

```text
versioned regulatory capabilities source descriptors plus supplied review references
    ↓
regulatory_capabilities REGULATORY-CAPABILITIES-DESIGN.md
    ↓
independently attributable review and coverage records
```

# Scalability

No semantic limit is imposed on eligible regulatory capabilities references, source editions or records. Use explicit scoped caller budgets for pages, bytes and record traversal. A canceled or truncated documentary review reports coverage and continuation rather than a false complete status.

# Determinism

Fix source edition, recorded/effective cut, entity and activity scope, and stable original identifiers. Sort equally scoped references consistently; conflicting versions and unknown references remain distinct rather than using encounter order or display label.

# Resource safety

Future implementation uses safe bounded processing and scoped temporary resources. Never include confidential evidence, credentials or underlying personal data in Git or public projections. Classification: Internal; publish only approved nonconfidential content. No external submissions, contacts, operational security work or financial effects are permitted by this document.

# Errors

Distinguish malformed documentary shape, unresolved source/target reference, conflicting identity or edition, incomplete coverage, unavailable review evidence and caller budget exhaustion. Retain the relevant scope and original identifier; do not turn unknown into permission or legal conclusions.

# Serialization

Version the record shape and preserve the named roles, source and review pointers, canonical namespace, recorded/effective cut and explicit status coverage. Missing, redacted, null and explicit zero remain distinct. The proposed roles are descriptive and introduce no active schema.

# Testing

Proposed isolated acceptance (NotRun): Architecture boundary: Two feature records share display name but distinct scope, one missing owner review; not activation. Compare owner-source linkages and immutable historical editions, including a missing mandatory reference.

Verify exact source and entity/activity scope, preserve predecessor references, and confirm the review result is not a grant, legal determination or owner-state mutation. Register acceptance requirements: Versioned; source and approval references; reject unresolved references; no implicit authorization. Neither test execution nor owner approval is claimed.

## Canonical alias reconciliation — approved documentation-only mapping (Batch 133)

This supplement preserves every preceding byte and every existing owning responsibility. The register names a canonical family for each legacy item but its exact referenced child path is absent from both the pinned tree and the proposed inventory. For documentary design only, resolve each responsibility to the existing canonical family document below, via the named section. On 21 December 2026 the repository owner explicitly approved these 32 legacy-to-canonical documentation mappings. This closes only the documentary alias disposition; it is not approval to import or merge this ZIP, not a new implementation module, duplicate registry, authority grant, or reviewed legal determination. Do not create the obsolete alias or missing child path solely to satisfy file count. All existing active code, data and configurations remain unchanged.

Canonical target: regulatory/regulatory_capabilities/REGULATORY-CAPABILITIES-DESIGN.md. Candidate 131 predecessor SHA-256: dab8dee06b168aece298c65cf677573949f0a96c0ed3d29519ccc7b6b1e3b96d. Pinned draft commit: ad1ab92eba34d692aa4ab992876ee5d7a72c7b52.

Every view references existing canonical identities, an explicit scope and source/review revision. Page by stable identity within caller budgets; report incomplete coverage and conflicting references without default permission. An absent predecessor, mismatched scope, unknown source, or unresolved review remains an unresolved documentary reference. No actual permission, activation, review decision, legal determination or runtime action is produced here. Proposed cases below are NotRun.

### alias-reconciliation-1

- Original register path: `regulatory/feature_permissions/FEATURE-PERMISSIONS-DESIGN.md` (master line 1277).
- Dangling recorded canonical reference: `regulatory/regulatory_capabilities/FEATURE-PERMISSIONS-DESIGN.md` (absent at pin and from inventory).
- Approved canonical documentary role (documentation only): Unify feature-scope descriptor references under Regulatory Capabilities; no second permission engine or authority registry.
- Integration consumer (register): Capabilities.
- Logical reference fields: FeatureRef, requirement ref, manifest ref, reviewed scope. These are descriptive roles, not a new schema.
- Proposed acceptance (NotRun): Alias and canonical family query refer to one documentary identity, with no grant.

### alias-reconciliation-2

- Original register path: `regulatory/feature_permissions/accounting/README.md` (master line 1280).
- Dangling recorded canonical reference: `regulatory/regulatory_capabilities/accounting/README.md` (absent at pin and from inventory).
- Approved canonical documentary role (documentation only): Index corporate applicability evidence for accounting feature scope, not accounting rules or financial posting.
- Integration consumer (register): Capabilities.
- Logical reference fields: Accounting feature ref, applicable activity ref, requirement ref, review ref. These are descriptive roles, not a new schema.
- Proposed acceptance (NotRun): An accounting feature listing without reviewed applicability evidence remains unassessed.

### alias-reconciliation-3

- Original register path: `regulatory/feature_permissions/banking_integrations/README.md` (master line 1284).
- Dangling recorded canonical reference: `regulatory/regulatory_capabilities/banking_integrations/README.md` (absent at pin and from inventory).
- Approved canonical documentary role (documentation only): Index corporate review evidence for banking-integration feature scope; integration owners retain connectivity and banking evidence.
- Integration consumer (register): Capabilities.
- Logical reference fields: Banking integration feature ref, activity ref, review evidence ref. These are descriptive roles, not a new schema.
- Proposed acceptance (NotRun): Two connectors with equal label and distinct feature IDs retain different evidence scope.

### alias-reconciliation-4

- Original register path: `regulatory/feature_permissions/capability_references/README.md` (master line 1288).
- Dangling recorded canonical reference: `regulatory/regulatory_capabilities/capability_references/README.md` (absent at pin and from inventory).
- Approved canonical documentary role (documentation only): Refer to canonical capability and feature identities without evaluating or creating capability permissions.
- Integration consumer (register): Capabilities.
- Logical reference fields: CapabilityRef, FeatureRef, source edition, scoped review ref. These are descriptive roles, not a new schema.
- Proposed acceptance (NotRun): A dangling capability reference stays unresolved rather than synthesizing a capability.

### alias-reconciliation-5

- Original register path: `regulatory/feature_permissions/cloud_services/README.md` (master line 1292).
- Dangling recorded canonical reference: `regulatory/regulatory_capabilities/cloud_services/README.md` (absent at pin and from inventory).
- Approved canonical documentary role (documentation only): Record reviewed corporate cloud-service scope references, not deployment or data transfer.
- Integration consumer (register): Capabilities.
- Logical reference fields: Cloud feature ref, deployment context ref, review evidence ref. These are descriptive roles, not a new schema.
- Proposed acceptance (NotRun): A deployed service without scope review is not evidence of authorization.

### alias-reconciliation-6

- Original register path: `regulatory/feature_permissions/financial_integrations/README.md` (master line 1296).
- Dangling recorded canonical reference: `regulatory/regulatory_capabilities/financial_integrations/README.md` (absent at pin and from inventory).
- Approved canonical documentary role (documentation only): Record corporate financial-integration feature scope review without settlement, payment or ledger authority.
- Integration consumer (register): Capabilities.
- Logical reference fields: Integration feature ref, corporate activity ref, review evidence ref. These are descriptive roles, not a new schema.
- Proposed acceptance (NotRun): A connector response and regulatory-scope review are separate records.

### alias-reconciliation-7

- Original register path: `regulatory/feature_permissions/insurance/README.md` (master line 1301).
- Dangling recorded canonical reference: `regulatory/regulatory_capabilities/insurance/README.md` (absent at pin and from inventory).
- Approved canonical documentary role (documentation only): Index corporate insurance-feature applicability questions, not underwriting or claim decisions.
- Integration consumer (register): Capabilities.
- Logical reference fields: Insurance feature ref, requirement ref, evidence revision. These are descriptive roles, not a new schema.
- Proposed acceptance (NotRun): A completed insurance-domain calculation cannot establish corporate review.

### alias-reconciliation-8

- Original register path: `regulatory/feature_permissions/investment/README.md` (master line 1305).
- Dangling recorded canonical reference: `regulatory/regulatory_capabilities/investment/README.md` (absent at pin and from inventory).
- Approved canonical documentary role (documentation only): Index reviewed investment-feature scope references; not securities recommendations, trade execution or permissions.
- Integration consumer (register): Capabilities.
- Logical reference fields: Investment feature ref, activity scope, independent review ref. These are descriptive roles, not a new schema.
- Proposed acceptance (NotRun): An available investment tool cannot substitute for reviewed corporate applicability.

### alias-reconciliation-9

- Original register path: `regulatory/feature_permissions/invoicing/README.md` (master line 1309).
- Dangling recorded canonical reference: `regulatory/regulatory_capabilities/invoicing/README.md` (absent at pin and from inventory).
- Approved canonical documentary role (documentation only): Index invoicing-feature applicability evidence, not issuance, tax computation or settlement.
- Integration consumer (register): Capabilities.
- Logical reference fields: Invoice feature ref, assessed activity, regulatory source ref, review state. These are descriptive roles, not a new schema.
- Proposed acceptance (NotRun): An issued invoice record does not satisfy missing corporate scope review.

### alias-reconciliation-10

- Original register path: `regulatory/feature_permissions/offline_services/README.md` (master line 1313).
- Dangling recorded canonical reference: `regulatory/regulatory_capabilities/offline_services/README.md` (absent at pin and from inventory).
- Approved canonical documentary role (documentation only): Record reviewed corporate offline service context and source freshness references, not offline grants or enforcement.
- Integration consumer (register): Capabilities.
- Logical reference fields: Offline feature ref, connectivity context, source edition, review ref. These are descriptive roles, not a new schema.
- Proposed acceptance (NotRun): An offline service description with stale reference evidence remains unassessed.

### alias-reconciliation-11

- Original register path: `regulatory/feature_permissions/payroll/README.md` (master line 1317).
- Dangling recorded canonical reference: `regulatory/regulatory_capabilities/payroll/README.md` (absent at pin and from inventory).
- Approved canonical documentary role (documentation only): Index reviewed corporate payroll-feature scope, not personal employee data, payroll calculation or payment.
- Integration consumer (register): Capabilities.
- Logical reference fields: Payroll feature ref, activity scope, reviewed requirement refs. These are descriptive roles, not a new schema.
- Proposed acceptance (NotRun): A completed payroll run is not evidence of corporate regulatory scope review.

### alias-reconciliation-12

- Original register path: `regulatory/feature_permissions/taxation/README.md` (master line 1322).
- Dangling recorded canonical reference: `regulatory/regulatory_capabilities/taxation/README.md` (absent at pin and from inventory).
- Approved canonical documentary role (documentation only): Index taxation-feature scope references, not current rates, tax advice, filing or payments.
- Integration consumer (register): Capabilities.
- Logical reference fields: Taxation feature ref, assessed corporate activity, source/review ref. These are descriptive roles, not a new schema.
- Proposed acceptance (NotRun): A valid calculation result and reviewed applicability remain distinct.

