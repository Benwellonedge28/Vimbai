**Status:** design specification. It is not evidence that anything described here is implemented.

### VIMBAI — Universal Document Infrastructure

### Comprehensive system design specification

Repository: [Benwellonedge28/Vimbai](https://github.com/Benwellonedge28/Vimbai)

Inspected commit: `5f179981658b2badbd33d787efbd085e7e8910d4`

Target design readiness: D4

Implementation language: Safe Rust

Scope: Universal business, financial, legal, institutional, operational and personal document infrastructure.

### 1\. Repository discovery and architectural correction

The repository inspection has revealed an important finding: Vimbai already has a documents crate.

The actual workspace manifest, `rust/Cargo.toml`, registers:

```text
rust/crates/platform/documents/
```

The previously proposed location does not currently exist:

```text
rust/crates/documents/
```

Therefore, Vimbai should expand its existing `platform/documents/` crate rather than introduce a duplicate crate or relocate it without an approved architectural reason.

| Location                            | Verified status                |
| ----------------------------------- | ------------------------------ |
| rust/crates/platform/documents/     | Registered workspace member    |
| rust/crates/documents/              | Does not exist                 |
| rust/crates/common/                 | Existing shared foundation     |
| rust/crates/kernel/ledger-core/     | Registered workspace member    |
| rust/crates/kernel/ledger-services/ | Registered workspace member    |
| rust/crates/domains/                | Existing business domain layer |

The repository's `AGENTS.md` also mandates explicit ownership, offline-first operation, database neutrality, financial correctness, security, privacy, extensibility, accessibility, resilience and long-term technological independence.

The design will preserve these architectural boundaries.

### 2\. Existing documents crate assessment

### 2.1 Verified directory structure

```text
rust/crates/platform/documents/
├── Cargo.toml
└── src/
    ├── lib.rs
    └── documents.rs
```

The existing package is named `vimbai_documents`.

Its current dependencies are:

```toml
[dependencies]
vimbai_common = { path = "../../common" }
vimbai_store = { path = "../../adapters/database" }
serde_json = { workspace = true }
```

The crate already prohibits unsafe Rust through `#![forbid(unsafe_code)]`.

### 2.2 Existing capabilities and limitations

The inspected source declares the following behaviour. These are source-level findings, not independently executed test results.

| Capability              | Existing behaviour                      |
| ----------------------- | --------------------------------------- |
| Document ownership      | Caller and Book scoped                  |
| Document storage        | Base64 content within stored records    |
| Integrity               | SHA-256 content checksums               |
| Duplicate detection     | Checksum-based                          |
| Document classification | Nine predefined document types          |
| File formats            | Ten predefined extensions               |
| Maximum file size       | Hardcoded 50 MiB                        |
| MIME identification     | Extension-based                         |
| Document deletion       | Soft and permanent deletion             |
| Document preview        | Images only                             |
| Document search         | Metadata, tags and extracted text       |
| Document relationships  | Linked-record support                   |
| OCR                     | Placeholder extraction, not genuine OCR |
| Database access         | Existing vimbai_store integration       |

The nine currently declared document types are:

```text
invoice
receipt
bank_statement
contract
tax_document
employee_record
purchase_order
journal_entry_document
other
```

The existing implementation is a foundation for storing and retrieving supporting documents. It must evolve into a substantially more capable document infrastructure.

The existing hardcoded file-size restriction, fixed format vocabulary, fixed document classification vocabulary and placeholder extraction require particular attention.

[Existing documents source](https://github.com/Benwellonedge28/Vimbai/blob/5f179981658b2badbd33d787efbd085e7e8910d4/rust/crates/platform/documents/src/documents.rs)

### PART I — PURPOSE AND ARCHITECTURE

### 3\. Institutional purpose

The documents crate shall provide universal, extensible document infrastructure for the entire Vimbai ecosystem.

It shall support documents throughout their lifecycle, from initial creation, receipt or digitisation to authorisation, distribution, independent verification, archival and lawful disposal.

It shall accommodate:

* Individuals and households.

* Sole traders and independent professionals.

* Communities and cooperatives.

* Partnerships and companies.

* Non-profit organisations and foundations.

* Financial institutions.

* Governments and municipalities.

* International organisations.

* Distributed and multinational organisations.

* Existing and future Book types.

The infrastructure must scale from a single offline device to distributed deployments managing billions of documents, subject to available resources and verified scalability characteristics.

### 4\. Fundamental mandates

The documents crate must preserve the following characteristics.

| Characteristic     | Requirement                                      |
| ------------------ | ------------------------------------------------ |
| Integrity          | Detect unauthorised content modifications        |
| Authenticity       | Establish verifiable document provenance         |
| Atomicity          | Prevent partially committed document records     |
| Consistency        | Maintain document and relationship invariants    |
| Isolation          | Prevent cross-organisation data leakage          |
| Durability         | Preserve committed records across failures       |
| Immutability       | Preserve issued document revisions               |
| Determinism        | Reproduce canonical representations              |
| Idempotency        | Prevent unintended duplicate operations          |
| Traceability       | Trace document origin and activities             |
| Recoverability     | Recover from interrupted operations              |
| Extensibility      | Add document types without rewriting the crate   |
| Sovereignty        | Support independent and self-hosted deployments  |
| Privacy            | Protect document contents and metadata           |
| Portability        | Enable complete document export and migration    |
| Accessibility      | Support users with different accessibility needs |
| Interoperability   | Exchange documents with external systems         |
| Offline-first      | Operate without permanent internet connectivity  |
| Resource awareness | Adapt processing to available hardware           |

No arbitrary hardcoded scalability limits shall be introduced. Resource budgets, quotas, parser limits and security restrictions must remain enforceable through configuration and deployment policies.

### 5\. Architectural ownership boundaries

The documents crate must not become another accounting, ledger, workflow, security or data-management implementation.

### Vimbai document architecture

Accounting

Invoicing

Payroll

Equity

Taxation

Other domains

Application orchestration

Business operations and cross-component coordination

### vimbai_documents

Schemas

Templates

Lifecycle

Rendering

Relationships

Revisions

Verification

Distribution

Archival

Common

Database

Identity

Access control

Offline sync

Events

Conceptual responsibility and integration architecture. Not a declaration of existing Cargo dependency edges.

### 5.1 Responsibility matrix

| Component       | Authoritative responsibility                                             |
| --------------- | ------------------------------------------------------------------------ |
| common          | Shared primitives, identifiers, money, hashes and foundational contracts |
| documents       | Document representation and lifecycle                                    |
| ledger-core     | Authoritative financial entries and ledger invariants                    |
| ledger-services | Ledger-facing application services                                       |
| accounting      | Accounting semantics and financial statement preparation                 |
| invoicing       | Invoice calculations and commercial rules                                |
| payroll         | Payroll calculations and employee remuneration                           |
| equity          | Ownership and equity semantics                                           |
| taxation        | Tax calculations and jurisdictional tax rules                            |
| reporting       | Report datasets and reporting semantics                                  |
| data            | Data-management capabilities                                             |
| multimodal      | OCR, recognition and multimodal extraction                               |
| workflow        | Business workflow and approval execution                                 |
| security        | Security policies and decisions                                          |
| identity        | Authoritative identity information                                       |
| rbac            | Role-based authorisation                                                 |
| abac            | Attribute-based authorisation                                            |
| tenancy         | Organisational isolation and tenant context                              |
| database        | Persistence and transaction implementation                               |
| offline-sync    | Synchronisation transport and coordination                               |
| events          | Event infrastructure                                                     |
| notifications   | Notification delivery                                                    |
| integrations    | External system connectivity                                             |
| audit           | Independent audit processes                                              |
| application     | Cross-component orchestration                                            |

The documents crate may consume authorised results and evidence from these components. It must not reimplement their authoritative logic.

### PART II — PROPOSED DIRECTORY ARCHITECTURE

### 6\. Expanded crate structure

The following is the proposed target structure, not a claim that these directories already exist.

```text
rust/crates/platform/documents/
├── AGENTS.md
├── Cargo.toml
├── README.md
├── CHANGELOG.md
│
├── src/
│   ├── lib.rs
│   ├── documents.rs
│   │
│   ├── foundation/
│   ├── contracts/
│   ├── registry/
│   ├── classification/
│   ├── schemas/
│   ├── metadata/
│   ├── templates/
│   ├── composition/
│   ├── formats/
│   ├── rendering/
│   ├── ingestion/
│   ├── content/
│   ├── attachments/
│   ├── numbering/
│   ├── lifecycle/
│   ├── revisions/
│   ├── relationships/
│   ├── collaboration/
│   ├── annotations/
│   ├── approvals/
│   ├── signatures/
│   ├── verification/
│   ├── provenance/
│   ├── extraction/
│   ├── indexing/
│   ├── search/
│   ├── retention/
│   ├── legal_hold/
│   ├── archival/
│   ├── redaction/
│   ├── distribution/
│   ├── interoperability/
│   ├── portability/
│   ├── jurisdiction/
│   ├── localisation/
│   ├── accessibility/
│   ├── synchronisation/
│   ├── concurrency/
│   ├── security/
│   ├── recovery/
│   ├── resources/
│   ├── observability/
│   ├── compatibility/
│   ├── configuration/
│   ├── diagnostics/
│   └── errors/
│
├── catalog/
│   ├── schemas/
│   ├── templates/
│   ├── profiles/
│   └── migrations/
│
├── tests/
│   ├── unit/
│   ├── integration/
│   ├── conformance/
│   ├── security/
│   ├── concurrency/
│   ├── offline/
│   ├── recovery/
│   ├── interoperability/
│   ├── migration/
│   ├── accessibility/
│   └── scale/
│
├── benches/
├── fixtures/
└── docs/
```

The `catalog/` directory is proposed for declarative document definitions and presentation assets. It must not contain independent implementations of business-domain rules.

### 7\. Foundation and integration contracts

```text
src/
├── foundation/
│   ├── mod.rs
│   ├── document.rs
│   ├── identity.rs
│   ├── reference.rs
│   ├── ownership.rs
│   ├── scope.rs
│   ├── descriptor.rs
│   ├── snapshot.rs
│   ├── invariants.rs
│   └── capabilities.rs
│
└── contracts/
    ├── mod.rs
    ├── repository.rs
    ├── content_store.rs
    ├── transaction.rs
    ├── authorization.rs
    ├── identity.rs
    ├── tenancy.rs
    ├── extraction.rs
    ├── rendering.rs
    ├── signing.rs
    ├── verification.rs
    ├── workflow.rs
    ├── domain_provider.rs
    ├── events.rs
    ├── synchronisation.rs
    ├── notifications.rs
    ├── clock.rs
    └── resource_provider.rs
```

### Responsibilities

`foundation/` defines the document aggregate, document-specific invariants, ownership, revision references and capability descriptions.

`contracts/` defines document-facing integration requirements. Existing compatible contracts must be reused rather than duplicated.

Document identities and references shared throughout Vimbai should use existing common identifiers or carefully introduced common primitives.

No business-domain implementation shall be embedded in these contracts.

### 8\. Document registry and classification

```text
src/
├── registry/
│   ├── mod.rs
│   ├── registration.rs
│   ├── discovery.rs
│   ├── resolution.rs
│   ├── namespaces.rs
│   ├── capabilities.rs
│   ├── dependencies.rs
│   ├── versioning.rs
│   ├── activation.rs
│   ├── deprecation.rs
│   └── validation.rs
│
└── classification/
    ├── mod.rs
    ├── document_type.rs
    ├── categories.rs
    ├── taxonomy.rs
    ├── labels.rs
    ├── sensitivity.rs
    ├── classification_rules.rs
    ├── reclassification.rs
    └── evidence.rs
```

The existing nine-type classification shall evolve into an extensible registry.

The registry shall support system, domain, industry, organisation, jurisdiction and user-defined document types.

Document type identifiers must be namespaced and versioned. A document type may declare required fields, supported lifecycle transitions, compatible formats, rendering templates and domain-provider requirements.

Classification must not grant access permissions. Sensitivity labels are inputs to authoritative security decisions.

### 9\. Schemas and metadata

```text
src/
├── schemas/
│   ├── mod.rs
│   ├── definition.rs
│   ├── fields.rs
│   ├── constraints.rs
│   ├── references.rs
│   ├── validation.rs
│   ├── versioning.rs
│   ├── compatibility.rs
│   ├── migration.rs
│   ├── extensions.rs
│   ├── resolution.rs
│   └── types/
│       ├── mod.rs
│       ├── scalar.rs
│       ├── structured.rs
│       ├── collections.rs
│       ├── monetary.rs
│       ├── temporal.rs
│       └── references.rs
│
└── metadata/
    ├── mod.rs
    ├── descriptive.rs
    ├── technical.rs
    ├── administrative.rs
    ├── preservation.rs
    ├── provenance.rs
    ├── custom.rs
    ├── tags.rs
    └── validation.rs
```

Schemas shall support structured fields, optional fields, repeating sections, custom fields, references, validation constraints and schema evolution.

Monetary fields must reuse Vimbai's authoritative monetary representation. Documents shall not introduce their own money type or financial rounding engine.

### 10\. Templates and composition

```text
src/
├── templates/
│   ├── mod.rs
│   ├── definition.rs
│   ├── registry.rs
│   ├── inheritance.rs
│   ├── overrides.rs
│   ├── variables.rs
│   ├── expressions.rs
│   ├── validation.rs
│   ├── versioning.rs
│   ├── preview.rs
│   └── layout/
│       ├── mod.rs
│       ├── page.rs
│       ├── sections.rs
│       ├── headers.rs
│       ├── footers.rs
│       ├── tables.rs
│       ├── typography.rs
│       ├── branding.rs
│       └── pagination.rs
│
└── composition/
    ├── mod.rs
    ├── builder.rs
    ├── binding.rs
    ├── sections.rs
    ├── tables.rs
    ├── expressions.rs
    ├── references.rs
    ├── validation.rs
    └── canonical.rs
```

Templates shall be configurable without recompiling Vimbai.

They shall support organisation branding, logos, languages, page layouts, conditional sections, tables, reusable components and approved jurisdictional variations.

Template expressions must be constrained, deterministic where required, resource-bounded and incapable of arbitrary system execution.

Templates shall display authoritative financial values rather than independently recalculate them.

### 11\. File formats and rendering

```text
src/
├── formats/
│   ├── mod.rs
│   ├── registry.rs
│   ├── detection.rs
│   ├── mime.rs
│   ├── validation.rs
│   ├── capabilities.rs
│   └── profiles/
│       ├── mod.rs
│       ├── pdf.rs
│       ├── pdfa.rs
│       ├── office.rs
│       ├── spreadsheet.rs
│       ├── image.rs
│       ├── text.rs
│       ├── html.rs
│       ├── xml.rs
│       ├── json.rs
│       └── csv.rs
│
└── rendering/
    ├── mod.rs
    ├── engine.rs
    ├── request.rs
    ├── result.rs
    ├── pagination.rs
    ├── fonts.rs
    ├── graphics.rs
    ├── preview.rs
    ├── deterministic.rs
    ├── streaming.rs
    └── providers/
        ├── mod.rs
        ├── pdf.rs
        ├── html.rs
        ├── office.rs
        ├── spreadsheet.rs
        └── text.rs
```

The existing ten-extension allowlist must evolve into a configurable format capability registry.

Extension, MIME declaration and actual file content must be reconciled before accepting a document as a trusted format.

Supported target formats may include PDF, PDF/A, DOCX, ODT, XLSX, ODS, CSV, HTML, XML, JSON, plain text, Markdown, JPEG, PNG, GIF, TIFF, WebP and other registered formats.

Each format must declare its actual capabilities: storage, parsing, preview, rendering, extraction, conversion and validation. Supporting storage of a format does not imply support for editing or rendering it.

### 12\. Ingestion and content management

```text
src/
├── ingestion/
│   ├── mod.rs
│   ├── request.rs
│   ├── validation.rs
│   ├── upload.rs
│   ├── streaming.rs
│   ├── resumable.rs
│   ├── batch.rs
│   ├── import.rs
│   ├── quarantine.rs
│   ├── duplicate_detection.rs
│   └── finalisation.rs
│
├── content/
│   ├── mod.rs
│   ├── descriptor.rs
│   ├── checksum.rs
│   ├── addressing.rs
│   ├── references.rs
│   ├── streaming.rs
│   ├── chunking.rs
│   ├── integrity.rs
│   ├── deduplication.rs
│   ├── garbage_collection.rs
│   └── migration.rs
│
└── attachments/
    ├── mod.rs
    ├── attachment.rs
    ├── collection.rs
    ├── relationships.rs
    ├── validation.rs
    └── lifecycle.rs
```

The current base64-in-record implementation shall remain supported through a compatibility path while scalable binary-content contracts are introduced.

The target architecture shall support streaming, resumable uploads, large documents, interrupted-transfer recovery, incremental hashing and configurable storage providers.

The documents crate must not implement another database or object-storage engine.

Deduplication must respect tenant isolation. Identical bytes may legitimately support different business records, so content deduplication and document identity must be treated separately.

### 13\. Numbering and lifecycle

```text
src/
├── numbering/
│   ├── mod.rs
│   ├── schemes.rs
│   ├── namespaces.rs
│   ├── sequences.rs
│   ├── reservations.rs
│   ├── allocation.rs
│   ├── formatting.rs
│   ├── offline.rs
│   ├── reconciliation.rs
│   └── validation.rs
│
└── lifecycle/
    ├── mod.rs
    ├── states.rs
    ├── transitions.rs
    ├── guards.rs
    ├── creation.rs
    ├── submission.rs
    ├── issuance.rs
    ├── publication.rs
    ├── amendment.rs
    ├── cancellation.rs
    ├── supersession.rs
    ├── expiration.rs
    ├── withdrawal.rs
    ├── deletion.rs
    └── restoration.rs
```

Document numbering shall support Book-specific, organisation-specific, jurisdiction-specific and document-type-specific sequences.

Offline numbering must support provisional identifiers or authorised reservations. It must not falsely guarantee globally gapless numbering during disconnected operation.

### Document lifecycle

Draft

Creation and editing

Submitted

Validation and review

Authorised

Required approvals obtained

Issued

Immutable issued revision

Distributed

Controlled delivery

Archived

Long-term preservation

Additional policy-controlled transitions

Rejected

Withdrawn

Superseded

Cancelled

Expired

Disposed

Not every document requires every state. Lifecycle profiles shall be configurable according to document type and applicable business rules.

### 14\. Revisions and relationships

```text
src/
├── revisions/
│   ├── mod.rs
│   ├── revision.rs
│   ├── history.rs
│   ├── snapshot.rs
│   ├── comparison.rs
│   ├── branching.rs
│   ├── merge.rs
│   ├── supersession.rs
│   └── integrity.rs
│
└── relationships/
    ├── mod.rs
    ├── relation.rs
    ├── relation_type.rs
    ├── graph.rs
    ├── traversal.rs
    ├── validation.rs
    ├── backlinks.rs
    ├── external.rs
    └── evidence.rs
```

Document relationships shall support arbitrary registered relation types, including:

* Supporting evidence.

* Amendment.

* Supersession.

* Contract fulfilment.

* Related invoice.

* Related payment.

* Related ledger transaction.

* Parent and child document.

* Translation.

* Duplicate content.

* Approval evidence.

* External reference.

The document relationship graph is not the authoritative ledger graph. Financial references must resolve through the appropriate domain or ledger services.

### 15\. Collaboration and annotations

```text
src/
├── collaboration/
│   ├── mod.rs
│   ├── sessions.rs
│   ├── participants.rs
│   ├── operations.rs
│   ├── changes.rs
│   ├── merge.rs
│   ├── conflicts.rs
│   └── checkpoints.rs
│
└── annotations/
    ├── mod.rs
    ├── annotation.rs
    ├── comments.rs
    ├── highlights.rs
    ├── anchors.rs
    ├── threads.rs
    ├── resolution.rs
    └── visibility.rs
```

Draft documents may support collaborative editing, comments, review notes and controlled conflict resolution.

Issued documents must not be silently modified through collaboration mechanisms.

### 16\. Approvals, signatures and verification

```text
src/
├── approvals/
│   ├── mod.rs
│   ├── requirements.rs
│   ├── requests.rs
│   ├── evidence.rs
│   ├── status.rs
│   └── issuance_guard.rs
│
├── signatures/
│   ├── mod.rs
│   ├── signature.rs
│   ├── request.rs
│   ├── signer.rs
│   ├── manifest.rs
│   ├── timestamp.rs
│   ├── multiple_signatures.rs
│   ├── detached.rs
│   └── evidence.rs
│
├── verification/
│   ├── mod.rs
│   ├── checksum.rs
│   ├── signature.rs
│   ├── provenance.rs
│   ├── qr.rs
│   ├── offline.rs
│   ├── trust_status.rs
│   └── report.rs
│
└── provenance/
    ├── mod.rs
    ├── origin.rs
    ├── custody.rs
    ├── transformations.rs
    ├── source_evidence.rs
    ├── manifest.rs
    └── history.rs
```

The documents crate shall coordinate document approval evidence and signature operations.

It shall not implement another workflow engine, identity provider, key-management system or cryptographic primitive library.

Independent verification shall distinguish:

| Verification outcome | Meaning                                                     |
| -------------------- | ----------------------------------------------------------- |
| Verified             | Required evidence validates under the selected trust policy |
| Modified             | Content integrity validation failed                         |
| Untrusted            | Signer or trust chain is not accepted                       |
| Revoked              | Relevant credential has been revoked                        |
| Expired              | Applicable credential or document has expired               |
| Indeterminate        | Required verification evidence is unavailable               |

A valid signature alone does not establish that the document's business claims are true or legally enforceable.

### 17\. Extraction, indexing and search

```text
src/
├── extraction/
│   ├── mod.rs
│   ├── request.rs
│   ├── result.rs
│   ├── confidence.rs
│   ├── provenance.rs
│   ├── review.rs
│   ├── corrections.rs
│   └── status.rs
│
├── indexing/
│   ├── mod.rs
│   ├── metadata.rs
│   ├── full_text.rs
│   ├── relationships.rs
│   ├── permissions.rs
│   ├── updates.rs
│   └── rebuild.rs
│
└── search/
    ├── mod.rs
    ├── query.rs
    ├── filters.rs
    ├── sorting.rs
    ├── pagination.rs
    ├── facets.rs
    ├── highlighting.rs
    ├── authorization.rs
    └── results.rs
```

The existing placeholder extraction must be retired in favour of integration with the multimodal crate.

Extraction shall preserve original content, extracted values, confidence, source coordinates where available, extraction-provider version and user corrections.

An extracted invoice must not automatically become an authorised financial transaction merely because OCR detected monetary values.

Search must enforce access restrictions on results, snippets, metadata, facets and related documents.

### 18\. Retention, legal holds and archival

```text
src/
├── retention/
│   ├── mod.rs
│   ├── policies.rs
│   ├── schedules.rs
│   ├── eligibility.rs
│   ├── exceptions.rs
│   ├── disposal.rs
│   └── evidence.rs
│
├── legal_hold/
│   ├── mod.rs
│   ├── hold.rs
│   ├── scope.rs
│   ├── activation.rs
│   ├── release.rs
│   └── enforcement.rs
│
└── archival/
    ├── mod.rs
    ├── package.rs
    ├── manifest.rs
    ├── preservation.rs
    ├── integrity.rs
    ├── format_migration.rs
    ├── retrieval.rs
    └── restoration.rs
```

The existing permanent deletion capability must become policy-controlled.

Documents subject to legal holds, statutory retention obligations or protected financial evidence must not be permanently deleted through an ordinary user request.

Archival shall preserve original content, issued revisions, metadata, verification evidence and applicable relationships.

### 19\. Redaction and distribution

```text
src/
├── redaction/
│   ├── mod.rs
│   ├── rules.rs
│   ├── regions.rs
│   ├── fields.rs
│   ├── derivative.rs
│   ├── metadata_cleaning.rs
│   └── verification.rs
│
└── distribution/
    ├── mod.rs
    ├── package.rs
    ├── recipients.rs
    ├── authorization.rs
    ├── sharing.rs
    ├── expiry.rs
    ├── revocation.rs
    ├── delivery_request.rs
    └── delivery_evidence.rs
```

Redacted documents must be separate derivatives. Hidden text, embedded attachments, metadata and revision histories must be considered when verifying redaction effectiveness.

Distribution shall support controlled sharing, printing, export, delivery requests and verification links through appropriate platform services.

Vimbai cannot guarantee revocation of copies already downloaded by an authorised recipient.

### 20\. Interoperability and portability

```text
src/
├── interoperability/
│   ├── mod.rs
│   ├── mappings.rs
│   ├── profiles.rs
│   ├── import.rs
│   ├── export.rs
│   ├── validation.rs
│   └── standards/
│       ├── mod.rs
│       ├── ubl.rs
│       ├── cii.rs
│       ├── peppol.rs
│       ├── xbrl.rs
│       └── custom.rs
│
└── portability/
    ├── mod.rs
    ├── export_package.rs
    ├── import_package.rs
    ├── manifest.rs
    ├── checksums.rs
    ├── dependency_resolution.rs
    ├── streaming.rs
    └── verification.rs
```

Vimbai shall support extensible document exchange profiles, including applicable electronic invoicing and financial reporting standards.

These modules shall handle document representation and mapping. Tax calculations, network transport and reporting calculations remain outside the crate.

Users must be able to export their documents, templates, metadata, relationships and verification evidence without dependence on a proprietary Vimbai cloud service.

### 21\. Jurisdiction, localisation and accessibility

```text
src/
├── jurisdiction/
│   ├── mod.rs
│   ├── profiles.rs
│   ├── resolution.rs
│   ├── effective_dates.rs
│   ├── required_fields.rs
│   ├── disclosures.rs
│   └── compatibility.rs
│
├── localisation/
│   ├── mod.rs
│   ├── languages.rs
│   ├── translations.rs
│   ├── formatting.rs
│   ├── calendars.rs
│   ├── typography.rs
│   └── writing_direction.rs
│
└── accessibility/
    ├── mod.rs
    ├── semantic_structure.rs
    ├── reading_order.rs
    ├── alternative_text.rs
    ├── tables.rs
    ├── tagged_output.rs
    └── validation.rs
```

Jurisdictional document profiles must be versioned and effective-dated.

Applicable legal requirements must originate from approved, authoritative policy providers rather than invented universal legal rules.

Localisation must support multiple languages, right-to-left scripts, local numbering conventions, currencies, date representations and culturally appropriate document layouts.

### PART III — UNIVERSAL DOCUMENT CATALOG

### 22\. Document catalog architecture

All twenty categories discussed earlier shall be supported through extensible declarative definitions.

```text
catalog/
├── schemas/
│   ├── sales/
│   ├── procurement/
│   ├── accounting/
│   ├── inventory/
│   ├── human_resources/
│   ├── legal/
│   ├── governance/
│   ├── taxation/
│   ├── banking_treasury/
│   ├── assets/
│   ├── budgeting/
│   ├── manufacturing/
│   ├── logistics/
│   ├── insurance_actuarial/
│   ├── audit_risk_compliance/
│   ├── projects/
│   ├── government/
│   ├── nonprofit_community/
│   ├── personal_household/
│   └── administration/
├── templates/
│   ├── standard/
│   ├── industry/
│   ├── jurisdiction/
│   ├── organisation/
│   └── custom/
├── profiles/
│   ├── formats/
│   ├── lifecycle/
│   ├── numbering/
│   ├── accessibility/
│   └── retention/
└── migrations/
    ├── schemas/
    ├── templates/
    └── legacy/
```

The catalog must not become a collection of hardcoded Rust implementations for individual documents.

Each registered document definition should declare its schema, presentation requirements, lifecycle profile, ownership, integration requirements and version.

### 23\. Sales and commercial documents

```text
sales/
├── quotations/
│   ├── quotation
│   ├── estimate
│   └── pro_forma_invoice
├── orders/
│   ├── sales_order
│   └── sales_agreement
├── invoicing/
│   ├── tax_invoice
│   ├── commercial_invoice
│   ├── recurring_invoice
│   ├── credit_note
│   └── debit_note
├── fulfilment/
│   ├── delivery_note
│   ├── sales_return
│   └── service_completion_certificate
└── customer/
    ├── receipt
    ├── customer_statement
    ├── price_list
    ├── refund_notice
    ├── warranty_certificate
    ├── subscription_agreement
    └── account_confirmation
```

### 24\. Purchasing and procurement documents

```text
procurement/
├── requisitions/
│   ├── purchase_requisition
│   └── procurement_approval
├── sourcing/
│   ├── request_for_quotation
│   ├── request_for_proposal
│   ├── request_for_information
│   └── supplier_quotation
├── purchasing/
│   ├── purchase_order
│   ├── supplier_invoice
│   ├── goods_received_note
│   └── purchase_return
├── tendering/
│   ├── tender_invitation
│   ├── tender_submission
│   └── bid_evaluation_report
└── suppliers/
    ├── supplier_statement
    ├── supplier_evaluation
    ├── procurement_contract
    └── supplier_onboarding
```

### 25\. Accounting and financial documents

```text
accounting/
├── vouchers/
│   ├── journal_voucher
│   ├── payment_voucher
│   ├── receipt_voucher
│   ├── contra_voucher
│   └── petty_cash_voucher
├── ledgers/
│   ├── general_ledger
│   ├── subsidiary_ledger
│   └── trial_balance
├── statements/
│   ├── financial_position
│   ├── income_statement
│   ├── cash_flow_statement
│   ├── changes_in_equity
│   ├── consolidated_statements
│   └── financial_statement_notes
├── reconciliation/
│   ├── bank_reconciliation
│   └── intercompany_reconciliation
└── management/
    ├── receivables_ageing
    ├── payables_ageing
    ├── expense_report
    ├── financial_disclosure
    ├── management_accounts
    └── accounting_adjustment
```

These are document representations of authoritative accounting results, not independent financial calculation implementations.

Statements must support any valid reporting interval or as-of time supplied by the accounting and reporting components.

### 26\. Inventory and warehouse documents

```text
inventory/
├── movements/
│   ├── stock_requisition
│   ├── stock_transfer
│   ├── stock_adjustment
│   ├── material_issue
│   ├── material_return
│   └── inventory_movement_report
├── warehouse/
│   ├── warehouse_receipt
│   ├── dispatch_note
│   ├── stock_reservation
│   └── consignment_stock_agreement
└── control/
    ├── stock_count_sheet
    ├── inventory_valuation
    ├── stock_damage_report
    ├── stock_write_off
    ├── batch_tracking
    └── expiry_report
```

### 27\. Human resources and payroll documents

```text
human_resources/
├── employment/
│   ├── employment_contract
│   ├── appointment_letter
│   ├── job_description
│   ├── employee_record
│   ├── recruitment_document
│   └── employment_certificate
├── remuneration/
│   ├── payslip
│   ├── payroll_register
│   ├── salary_adjustment
│   ├── employee_loan_agreement
│   ├── pension_statement
│   └── expense_claim
├── attendance/
│   ├── timesheet
│   ├── attendance_record
│   ├── leave_application
│   └── leave_approval
└── personnel/
    ├── performance_appraisal
    ├── disciplinary_notice
    ├── promotion_letter
    ├── termination_letter
    ├── resignation_letter
    └── training_record
```

### 28\. Legal and contractual documents

```text
legal/
├── commercial/
│   ├── non_disclosure_agreement
│   ├── memorandum_of_understanding
│   ├── partnership_agreement
│   ├── shareholder_agreement
│   ├── service_level_agreement
│   ├── licensing_agreement
│   └── franchise_agreement
├── property_financing/
│   ├── lease_agreement
│   ├── rental_agreement
│   ├── loan_agreement
│   └── guarantee_agreement
├── rights/
│   ├── intellectual_property_agreement
│   ├── settlement_agreement
│   ├── power_of_attorney
│   └── data_processing_agreement
└── administration/
    ├── contract_amendment
    ├── contract_termination
    ├── legal_notice
    └── terms_and_conditions
```

### 29\. Corporate governance documents

```text
governance/
├── establishment/
│   ├── memorandum_of_association
│   ├── articles_of_association
│   ├── constitution
│   ├── trust_deed
│   └── founding_document
├── meetings/
│   ├── board_resolution
│   ├── shareholder_resolution
│   ├── meeting_agenda
│   ├── meeting_minutes
│   └── annual_general_meeting_notice
├── ownership/
│   ├── share_certificate
│   ├── share_register
│   ├── beneficial_ownership_register
│   ├── directors_register
│   └── dividend_declaration
└── institutional/
    ├── governance_policy
    ├── delegation_of_authority
    ├── conflict_of_interest_declaration
    ├── committee_report
    ├── succession_plan
    └── organisational_chart
```

### 30\. Taxation and statutory documents

```text
taxation/
├── returns/
│   ├── vat_return
│   ├── gst_return
│   ├── corporate_income_tax_return
│   ├── personal_income_tax_return
│   ├── payroll_tax_return
│   ├── excise_duty_return
│   └── statutory_annual_return
├── certificates/
│   ├── withholding_tax_certificate
│   ├── tax_clearance_certificate
│   └── tax_exemption_certificate
└── compliance/
    ├── tax_assessment
    ├── customs_declaration
    ├── regulatory_submission
    ├── tax_reconciliation
    ├── transfer_pricing_documentation
    └── tax_payment_confirmation
```

### 31\. Banking and treasury documents

```text
banking_treasury/
├── banking/
│   ├── bank_statement
│   ├── payment_instruction
│   ├── remittance_advice
│   ├── deposit_slip
│   ├── cash_withdrawal
│   └── cash_transfer
├── financing/
│   ├── loan_statement
│   ├── debt_schedule
│   ├── bank_guarantee
│   ├── letter_of_credit
│   ├── financing_agreement
│   └── debt_covenant_report
└── treasury/
    ├── cash_position_report
    ├── liquidity_forecast
    ├── treasury_report
    ├── foreign_exchange_confirmation
    └── investment_confirmation
```

### 32\. Assets and property documents

```text
assets/
├── lifecycle/
│   ├── asset_acquisition
│   ├── asset_register
│   ├── asset_transfer
│   └── asset_disposal
├── valuation/
│   ├── depreciation_schedule
│   ├── asset_valuation
│   └── impairment_report
├── maintenance/
│   ├── maintenance_record
│   ├── inspection_certificate
│   └── equipment_warranty
└── ownership/
    ├── property_ownership_document
    ├── title_deed
    ├── vehicle_registration
    ├── asset_custody_agreement
    ├── capital_expenditure_approval
    └── construction_completion_certificate
```

### 33\. Budgeting and planning documents

```text
budgeting/
├── budgets/
│   ├── annual_budget
│   ├── departmental_budget
│   ├── project_budget
│   ├── household_budget
│   ├── capital_budget
│   ├── operating_budget
│   ├── budget_amendment
│   └── budget_approval
├── forecasting/
│   ├── budget_variance_report
│   ├── financial_forecast
│   ├── cash_flow_projection
│   └── scenario_analysis
└── planning/
    ├── business_plan
    ├── strategic_plan
    ├── feasibility_study
    └── investment_proposal
```

### 34\. Manufacturing and production documents

```text
manufacturing/
├── production/
│   ├── bill_of_materials
│   ├── production_order
│   ├── work_order
│   ├── material_requisition
│   ├── production_schedule
│   ├── job_card
│   └── production_completion
├── costing/
│   ├── manufacturing_cost_sheet
│   ├── waste_and_scrap_report
│   └── production_variance
└── quality/
    ├── quality_inspection
    ├── equipment_maintenance_schedule
    ├── product_specification
    ├── batch_production_record
    └── subcontracting_order
```

### 35\. Logistics and international trade documents

```text
logistics/
├── shipping/
│   ├── packing_list
│   ├── bill_of_lading
│   ├── air_waybill
│   ├── shipping_instruction
│   ├── freight_invoice
│   └── cargo_manifest
├── customs/
│   ├── certificate_of_origin
│   ├── import_permit
│   ├── export_permit
│   └── customs_clearance
└── transport/
    ├── proof_of_delivery
    ├── transport_order
    ├── consignment_note
    ├── shipping_insurance_certificate
    ├── cargo_inspection
    └── freight_reconciliation
```

### 36\. Insurance and actuarial documents

```text
insurance_actuarial/
├── policies/
│   ├── insurance_policy
│   ├── insurance_quotation
│   ├── premium_notice
│   ├── insurance_certificate
│   ├── policy_renewal
│   └── beneficiary_declaration
├── claims/
│   ├── claim_form
│   ├── claim_assessment
│   └── claim_settlement
├── underwriting/
│   ├── underwriting_report
│   ├── reinsurance_agreement
│   └── risk_exposure_report
└── actuarial/
    ├── actuarial_valuation
    ├── actuarial_assumption_schedule
    ├── technical_provision_report
    ├── loss_development_report
    └── solvency_report
```

The documents crate shall not perform actuarial calculations. These definitions consume authoritative actuarial or insurance-domain outputs when available.

### 37\. Audit, risk and compliance documents

```text
audit_risk_compliance/
├── audit/
│   ├── internal_audit_report
│   ├── external_audit_report
│   ├── audit_working_paper
│   ├── audit_evidence
│   ├── audit_confirmation
│   └── management_representation_letter
├── risk/
│   ├── risk_register
│   ├── risk_assessment
│   ├── internal_control_assessment
│   ├── incident_report
│   └── fraud_investigation_report
└── compliance/
    ├── compliance_checklist
    ├── corrective_action_report
    ├── business_continuity_plan
    ├── disaster_recovery_plan
    ├── regulatory_inspection
    ├── security_assessment
    └── compliance_certificate
```

### 38\. Project management documents

```text
projects/
├── initiation/
│   ├── project_proposal
│   ├── project_charter
│   └── statement_of_work
├── execution/
│   ├── project_schedule
│   ├── project_budget
│   ├── progress_report
│   ├── milestone_certificate
│   ├── change_request
│   ├── resource_allocation
│   ├── contractor_agreement
│   └── project_expenditure_report
└── completion/
    ├── project_completion_report
    ├── project_handover
    └── project_evaluation
```

### 39\. Government and public sector documents

```text
government/
├── public_finance/
│   ├── appropriation_document
│   ├── public_expenditure_warrant
│   ├── government_budget
│   ├── public_debt_report
│   ├── revenue_collection_report
│   ├── government_financial_statement
│   └── intergovernmental_transfer
├── public_administration/
│   ├── public_procurement_document
│   ├── grant_allocation
│   ├── public_asset_register
│   ├── municipal_billing_statement
│   └── public_service_contract
└── accountability/
    ├── parliamentary_financial_submission
    ├── development_programme_report
    └── public_accountability_report
```

### 40\. NGOs, charities and community documents

```text
nonprofit_community/
├── membership/
│   ├── membership_register
│   ├── membership_certificate
│   ├── membership_contribution_statement
│   ├── community_constitution
│   └── community_meeting_minutes
├── funding/
│   ├── donation_receipt
│   ├── donation_agreement
│   ├── grant_application
│   ├── grant_agreement
│   ├── grant_expenditure_report
│   ├── donor_report
│   ├── fundraising_report
│   ├── restricted_fund_report
│   └── sponsorship_agreement
└── programmes/
    ├── beneficiary_register
    ├── volunteer_agreement
    └── programme_impact_report
```

### 41\. Personal and household documents

```text
personal_household/
├── financial/
│   ├── personal_financial_statement
│   ├── personal_net_worth_statement
│   ├── household_expenditure_record
│   ├── personal_loan_agreement
│   ├── savings_agreement
│   ├── family_contribution_record
│   └── debt_repayment_schedule
├── living/
│   ├── rental_agreement
│   ├── school_fee_statement
│   ├── utility_bill
│   ├── medical_expense_record
│   └── insurance_record
└── estate/
    ├── personal_asset_ownership
    ├── estate_inventory
    ├── inheritance_record
    └── will_and_testament
```

### 42\. General business administration documents

```text
administration/
├── correspondence/
│   ├── business_correspondence
│   ├── official_letter
│   ├── internal_memorandum
│   ├── circular
│   ├── notice
│   └── authorisation_letter
├── operations/
│   ├── business_proposal
│   ├── standard_operating_procedure
│   ├── company_policy
│   ├── meeting_record
│   ├── service_request
│   └── inspection_report
├── registration/
│   ├── business_licence
│   ├── operating_permit
│   ├── registration_certificate
│   └── accreditation_certificate
└── customer_service/
    ├── customer_complaint
    ├── customer_feedback_report
    └── incident_record
```

All these categories shall be extensible. Adding an industry, Book type or document definition must not require modifying the fundamental document engine.

Catalog inclusion does not mean Vimbai already implements the corresponding business domain.

### PART IV — SECURITY, RESILIENCE AND SCALE

### 43\. Offline-first synchronisation

```text
src/synchronisation/
├── mod.rs
├── change_descriptor.rs
├── revision_exchange.rs
├── content_manifest.rs
├── missing_content.rs
├── conflict_detection.rs
├── conflict_resolution.rs
├── offline_issuance.rs
├── reconciliation.rs
└── checkpoints.rs
```

Users shall be able to create, edit, search, render and store supported documents offline.

Synchronisation shall exchange document revisions and content references through the existing offline-sync infrastructure.

Concurrent offline modifications to an issued document must never be resolved through silent last-write-wins replacement.

Operations requiring unavailable authoritative approval, identity evidence or numbering reservations must remain provisional or blocked until their requirements can be satisfied.

### 44\. Concurrency and consistency

```text
src/concurrency/
├── mod.rs
├── revision_guard.rs
├── optimistic.rs
├── idempotency.rs
├── issuance_guard.rs
├── numbering_guard.rs
├── duplicate_guard.rs
├── conflict.rs
└── consistency.rs
```

The system shall prevent duplicate issuance, lost updates, conflicting revisions, inconsistent numbering and orphaned content references.

Document issuance must bind an exact revision, schema version, template version, authorisation evidence and applicable domain snapshot.

Database transactions and concurrency primitives must be provided by existing infrastructure.

### 45\. Document-specific security

```text
src/security/
├── mod.rs
├── access_context.rs
├── authorization_guard.rs
├── tenant_boundary.rs
├── sensitivity.rs
├── content_validation.rs
├── untrusted_content.rs
├── quarantine.rs
├── secure_preview.rs
├── secure_export.rs
├── metadata_protection.rs
├── evidence_protection.rs
└── policy_enforcement.rs
```

The documents crate must enforce authoritative security decisions at every document operation boundary.

Security coverage shall include malicious documents, parser attacks, archive bombs, embedded scripts, malicious links, unauthorised sharing, metadata leakage, cross-tenant access, signature substitution and document tampering.

The crate shall not trust client-provided identities, roles or approval claims as authoritative evidence.

### 46\. Recovery and resilience

```text
src/recovery/
├── mod.rs
├── interrupted_upload.rs
├── interrupted_issuance.rs
├── incomplete_rendering.rs
├── reconciliation.rs
├── orphan_detection.rs
├── integrity_scan.rs
├── index_rebuild.rs
├── restoration.rs
└── repair_report.rs
```

A failure in one organisation must not compromise another organisation's documents.

The system must support recovery from interrupted uploads, crashes, power loss, storage exhaustion, unavailable extraction providers, failed rendering and interrupted synchronisation.

Original documents must remain recoverable even when derived previews or search indexes fail.

### 47\. Resource management

```text
src/resources/
├── mod.rs
├── capabilities.rs
├── budgets.rs
├── quotas.rs
├── streaming.rs
├── backpressure.rs
├── scheduling.rs
├── cancellation.rs
└── degradation.rs
```

Resource policies must adapt to available memory, storage, processor capacity, network conditions and deployment configuration.

| Deployment                  | Expected behaviour                                   |
| --------------------------- | ---------------------------------------------------- |
| Low-resource offline device | Incremental processing and limited optional previews |
| Smartphone                  | Local storage and background processing              |
| Desktop                     | Larger document batches and richer rendering         |
| Small server                | Concurrent organisation operations                   |
| Enterprise server           | Distributed processing and storage integration       |
| Federated deployment        | Sovereign document ownership and controlled exchange |

No deployment must be forced to activate every renderer, extraction provider or optional document capability.

### 48\. Observability, configuration and errors

```text
src/
├── observability/
│   ├── mod.rs
│   ├── metrics.rs
│   ├── tracing.rs
│   ├── health.rs
│   └── privacy.rs
├── configuration/
│   ├── mod.rs
│   ├── defaults.rs
│   ├── profiles.rs
│   ├── validation.rs
│   └── resolution.rs
├── diagnostics/
│   ├── mod.rs
│   ├── integrity.rs
│   ├── compatibility.rs
│   └── reports.rs
└── errors/
    ├── mod.rs
    ├── codes.rs
    ├── validation.rs
    ├── conflict.rs
    ├── security.rs
    ├── storage.rs
    ├── rendering.rs
    └── recovery.rs
```

Errors must be structured, stable and machine-readable.

Diagnostic logs must not expose confidential document contents, credentials, private keys or unnecessary personal information.

### PART V — APPLICATION INTEGRATION

### 49\. Universal document processing pipeline

Create, receive, scan or import

Document acquisition

Validate and quarantine

Content and format safety

Register content

Identity, checksum and provenance

Classify and extract

Document schema and multimodal integration

Review and authorise

Identity, RBAC, ABAC and workflow

Process business operation

Application and relevant domain

Generate issued revision

Authoritative results and immutable snapshot

Sign and distribute

Verification and delivery evidence

Preserve and retrieve

Search, retention, archival and recovery

Financial processing is conditional. A general memorandum, meeting agenda or business licence does not require a ledger transaction.

### 50\. End-to-end financial integration

For a supplier invoice, the application layer shall coordinate the relevant document, procurement, payables, accounting and ledger operations.

Supplier invoice

Original document and structured data

Domain validation and authorisation

Documents

Revision and evidence

Ledger services

Financial operation

Committed business outcome

Document and ledger references reconciled

Where operations share a transaction boundary, atomic commitment should be used. Across independent transactional systems, durable coordination, idempotency and reconciliation are required.

A failed financial operation must never be represented as successfully posted merely because a PDF was generated.

### 51\. Continuous financial reporting

Consistent with Vimbai's accounting objectives, users must be able to request documents representing financial results at any supported minute, hour, day, month, year or custom reporting interval.

Each generated financial document should preserve:

* Reporting interval.

* As-of timestamp.

* Authoritative ledger checkpoint.

* Accounting framework.

* Reporting currency.

* Relevant calculation-policy versions.

* Source report identifier.

* Generation timestamp.

* Whether the results are provisional or final.

Previously issued financial documents remain historical snapshots. Later transactions must not silently rewrite them.

### 52\. Vimbai Intelligence integration

Vimbai Intelligence may consume authorised document information to detect:

* Duplicate invoices and receipts.

* Missing supporting documents.

* Inconsistent document relationships.

* Expired contracts and licences.

* Missing approvals.

* Unusual transaction evidence.

* Unreconciled purchase documents.

* Inconsistent document numbering.

* Suspicious amendments.

* Missing statutory submissions.

* Potentially incomplete audit evidence.

The documents crate supplies reliable document information. It does not implement a separate intelligence engine.

### 53\. Multimodal and OCR+ integration

The documents crate shall support receiving digitised paper documents, photographs, scanned books, spreadsheets, structured electronic documents and other supported media.

The multimodal component shall perform recognition and extraction. The documents crate shall preserve original content, extracted representations, confidence information, review status and provenance.

This supports migration from existing software systems and physical accounting books without compromising original evidence.

### 54\. Book-specific user experience

Document capabilities shall appear within the applicable Book context.

Company Book

### Documents

Search documents

Create

Scan

Import

Document workspace

All documents

Drafts

Awaiting approval

Issued documents

Categories

Expiring documents

Archives

Templates

Proposed Book-specific document interface.

A Personal Book should not overwhelm its users with government procurement documents, corporate share registers or actuarial reports.

The registry and applicable entitlement policies shall determine which document capabilities are available in each Book.

The documents crate must not implement independent subscription or monetisation logic.

### PART VI — MIGRATION AND COMPATIBILITY

### 55\. Preserve and expand existing implementation

```text
src/compatibility/
├── mod.rs
├── legacy_document.rs
├── legacy_types.rs
├── legacy_formats.rs
├── legacy_content.rs
├── legacy_search.rs
├── legacy_links.rs
├── legacy_deletion.rs
├── legacy_extraction.rs
└── migration.rs
```

The existing `src/documents.rs` shall initially remain a compatibility facade.

Its implementation should be incrementally decomposed into the appropriate modules while preserving supported external behaviour, except where an approved security or correctness correction requires a change.

| Existing functionality   | Proposed destination               |
| ------------------------ | ---------------------------------- |
| DOCUMENT record kind     | Foundation and persistence mapping |
| ALLOWED_EXTENSIONS       | Format registry compatibility      |
| MAX_FILE_SIZE            | Configurable resource policy       |
| DOCUMENT_TYPES           | Legacy document-type registry      |
| Extension identification | Format detection                   |
| MIME mapping             | Format registry                    |
| SHA-256 checksums        | Content integrity                  |
| Base64 content           | Legacy content adapter             |
| Duplicate detection      | Content deduplication              |
| Document search          | Search and indexing                |
| Soft deletion            | Lifecycle                          |
| Permanent deletion       | Retention and disposal             |
| Placeholder extraction   | Multimodal integration             |
| Document links           | Relationships                      |

Migration must preserve document identifiers, Book ownership, checksums, original content, metadata, deletion status and existing relationships.

Placeholder OCR results must not be misrepresented as genuine verified extraction evidence.

### PART VII — VERIFICATION AND IMPLEMENTATION

### 56\. Testing architecture

```text
tests/
├── unit/
│   ├── schema_validation.rs
│   ├── document_invariants.rs
│   ├── lifecycle_transitions.rs
│   └── numbering.rs
├── integration/
│   ├── database.rs
│   ├── application.rs
│   ├── accounting.rs
│   ├── invoicing.rs
│   ├── multimodal.rs
│   └── workflow.rs
├── conformance/
│   ├── formats.rs
│   ├── canonicalisation.rs
│   ├── provider_contracts.rs
│   └── cross_backend.rs
├── security/
│   ├── tenant_isolation.rs
│   ├── authorization.rs
│   ├── malicious_content.rs
│   ├── metadata_leakage.rs
│   ├── signature_tampering.rs
│   └── legal_hold.rs
├── concurrency/
│   ├── simultaneous_issuance.rs
│   ├── revision_conflicts.rs
│   └── numbering_conflicts.rs
├── offline/
│   ├── offline_creation.rs
│   ├── offline_rendering.rs
│   └── synchronisation_conflicts.rs
├── recovery/
│   ├── interrupted_upload.rs
│   ├── interrupted_commit.rs
│   └── restoration.rs
├── migration/
│   ├── legacy_records.rs
│   ├── content_migration.rs
│   └── compatibility.rs
├── interoperability/
│   ├── import_export.rs
│   └── independent_verification.rs
├── accessibility/
│   ├── reading_order.rs
│   └── accessible_rendering.rs
└── scale/
    ├── large_documents.rs
    ├── large_catalogs.rs
    ├── large_organisations.rs
    └── distributed_processing.rs
```

### 57\. Benchmark architecture

```text
benches/
├── ingestion.rs
├── streaming.rs
├── checksum.rs
├── schema_validation.rs
├── template_rendering.rs
├── search.rs
├── relationships.rs
├── concurrent_issuance.rs
├── synchronisation.rs
└── recovery.rs
```

Performance claims must be established through reproducible measurements across representative deployment profiles.

Support for billions of documents is a design objective, not a verified current capability.

### 58\. Documentation architecture

```text
docs/
├── README.md
├── ARCHITECTURE.md
├── RESPONSIBILITY_BOUNDARIES.md
├── INVARIANTS.md
├── DEPENDENCIES.md
├── DOCUMENT_MODEL.md
├── DOCUMENT_CATALOG.md
├── SCHEMA_SPECIFICATION.md
├── TEMPLATE_SPECIFICATION.md
├── LIFECYCLE_SPECIFICATION.md
├── SECURITY_MODEL.md
├── THREAT_MODEL.md
├── CONCURRENCY_MODEL.md
├── OFFLINE_MODEL.md
├── RETENTION_MODEL.md
├── VERIFICATION_MODEL.md
├── INTEROPERABILITY.md
├── ACCESSIBILITY.md
├── MIGRATION.md
├── RECOVERY.md
├── PERFORMANCE.md
├── TESTING.md
├── IMPLEMENTATION_PLAN.md
├── READINESS.md
└── components/
    ├── foundation/
    ├── contracts/
    ├── registry/
    ├── schemas/
    ├── templates/
    ├── rendering/
    ├── ingestion/
    ├── lifecycle/
    ├── security/
    └── ...
```

Every implementation file must receive a corresponding component-level specification defining its purpose, responsibilities, dependencies, interfaces, invariants, failure modes, security considerations, resource behaviour, tests and acceptance criteria.

The exact documentation locations must follow the repository's applicable documentation conventions.

### 59\. Dependency-first implementation sequence

| Phase | Deliverable                                                 |
| ----- | ----------------------------------------------------------- |
| 1     | Complete repository discovery and dependency reconciliation |
| 2     | Preserve existing behaviour through compatibility tests     |
| 3     | Foundation and integration contracts                        |
| 4     | Dynamic document registry and schemas                       |
| 5     | Streaming content and configurable format policies          |
| 6     | Metadata and relationships                                  |
| 7     | Lifecycle, revisions and numbering                          |
| 8     | Templates and composition                                   |
| 9     | Rendering and accessible output                             |
| 10    | Authorisation and workflow integration                      |
| 11    | Signature and independent verification integration          |
| 12    | Multimodal and OCR+ integration                             |
| 13    | Search and indexing                                         |
| 14    | Retention, legal holds and archival                         |
| 15    | Distribution and interoperability                           |
| 16    | Offline synchronisation and concurrency                     |
| 17    | Recovery and resource management                            |
| 18    | All twenty document catalog families                        |
| 19    | Application and Book-specific UI integration                |
| 20    | Security, scale and conformance verification                |

### 60\. Production acceptance criteria

The documents crate must not be declared production-ready until the applicable requirements are implemented and independently verified.

### Production acceptance checklist

0/18

Existing supported documents migrate without data loss

No duplicate authoritative financial or business logic

No unauthorised cross-tenant document access

Configurable resource and format policies

Genuine extraction replaces placeholder OCR

Document schemas and templates are extensible

Issued document revisions preserve integrity

Concurrent issuance and numbering are safe

Interrupted operations recover correctly

Offline document operations are supported

Legal holds prevent unauthorised disposal

Independent verification is supported

All applicable document catalog families are validated

Import and export preserve document information

Cross-backend conformance is demonstrated

Application and domain integrations pass end-to-end tests

Security and performance claims have reproducible evidence

Repository governance and documentation requirements are satisfied

This checklist is for tracking future verification, not evidence that these requirements have already passed.

### PART VIII — FINAL ARCHITECTURAL DECISION

### 61\. Final placement

Existing crate to expand

`rust/crates/platform/documents/`

Existing package name to preserve

`vimbai_documents`

Architectural classification

Universal platform document infrastructure

Target readiness

D4 — subject to completed evidence-backed design review

There is no need to create another documents crate under `common/`, `domains/` or `kernel/`.

Vimbai should preserve its existing documents crate and expand it into universal infrastructure capable of supporting the entire documentary history of an individual, household, organisation or institution.

  





## TRUST design upgrade: implementation handoff

Preserve existing owners, compatibility obligations and published interfaces. Treat the evidence packet as additional design and test requirements; do not enable behavior from documentation alone.

See [repository adoption and verification](../../../../review/BATCH-118-REPOSITORY-ADOPTION.md). The existing design above is retained verbatim. These additions are proposed requirements, not runtime evidence or blanket supersession.

**Batch 093 implementation handoff reconciliation.** Only purpose-authorized scoped lineage, never automatic cross-Book archive or attachments. See [operation contracts](../../../../review/BATCH-093-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-093-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 091 implementation handoff reconciliation.** Private components and identifiers stay protected through derivative views and exports. See [operation contracts](../../../../review/BATCH-091-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-091-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 082 implementation handoff reconciliation.** Keep personal merchant or bank evidence in original custody and disclose only purpose-approved derivatives. See [operation contracts](../../../../review/BATCH-082-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-082-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 079 implementation handoff reconciliation.** Bind immutable proof; derive and authorize a redacted rendition separately. See [operation contracts](../../../../review/BATCH-079-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-079-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 076 implementation handoff reconciliation.** Excluded attachment contents, derivatives, names, locators and digests are absent from user-facing export and diagnostics. See [operation contracts](../../../../review/BATCH-076-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-076-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 075 implementation handoff reconciliation.** Keep proof-of-delivery originals and versions with exact quantities and scoped authority; an attachment or placeholder OCR label does not prove acceptance. See [operation contracts](../../../../review/BATCH-075-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-075-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 074 implementation handoff reconciliation.** Preserve executed lease bytes, revised agreements and schedule proofs independently; lease attachment or printed due date is not payment authority. See [operation contracts](../../../../review/BATCH-074-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-074-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 068 implementation handoff reconciliation.** No send on scheduled generation; preserve separately issued immutable invoice artifacts, delivery grants and exact receiver scope. See [operation contracts](../../../../review/BATCH-068-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-068-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 067 implementation handoff reconciliation.** Private acknowledgments preserve cash observation and applied credit details independently; rendering an artifact is not settlement or external delivery. See [operation contracts](../../../../review/BATCH-067-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-067-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 065 implementation handoff reconciliation.** Retain private artifact revisions, original terms and acknowledgment corrections without rewriting old bytes or disclosing donors. See [operation contracts](../../../../review/BATCH-065-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-065-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 062 implementation handoff reconciliation.** Original receipt is immutable; retain derivatives and corrections with complete scoped digests, anchors and review lineage. See [operation contracts](../../../../review/BATCH-062-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-062-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 061 implementation handoff reconciliation.** Retain distinct issued artifact IDs, checksums, cut, access and predecessor/successor links without overwriting original files. See [operation contracts](../../../../review/BATCH-061-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-061-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 060 implementation handoff reconciliation.** Keep issued artifacts under original scoped policy and revision; product downgrade is not deletion or publication authority. See [operation contracts](../../../../review/BATCH-060-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-060-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 059 implementation handoff reconciliation.** Retain signed agreement, handover, inspection and receipt as independently scoped document revisions. See [operation contracts](../../../../review/BATCH-059-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-059-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 058 implementation handoff reconciliation.** Preserve issued payslip bytes and revisions; link successor with revocable employee-scoped delivery and no public payroll payload. See [operation contracts](../../../../review/BATCH-058-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-058-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 057 implementation handoff reconciliation.** Link immutable invoice, bank statement and quote revisions without exposing other Books or rewriting originals. See [operation contracts](../../../../review/BATCH-057-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-057-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 056 implementation handoff reconciliation.** Retain immutable evidence references with revision and digest; archive import is not approval, posting or budget authority. See [operation contracts](../../../../review/BATCH-056-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-056-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 047 implementation handoff reconciliation.** Classify report exports as separately scoped derived artifacts. A document, attachment manifest or successful download does not constitute transferable Book data or recovery qualification. See [operation contracts](../../../../review/BATCH-047-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-047-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 046 implementation handoff reconciliation.** Separate portable packet evidence read/verification from redistribution and installation. Preserve authorized historical revision and qualify exact derivatives separately. See [operation contracts](../../../../review/BATCH-046-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-046-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 045 implementation handoff reconciliation.** Exact report artifact custody, authorized read and explicit distribution permission are separate. Correcting or superseding an artifact cannot conceal prior delivery or bypass approval for a newly named audience. See [operation contracts](../../../../review/BATCH-045-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-045-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 112 reconciliation.** Separate original media custody, derivative preview, review, scoped attachment and any later journal effect. See [depth review](../../../../review/BATCH-112-IMPORT-CAPTURE-EXPORT-PACKET.md).


---

## Candidate 102: source-anchored implementation readiness

# Ownership

This file owns the design for document custody, allowed rendition and export package bytes.

# Does not own

This file does not own business treatment, approval grants or ledger effects.

# Invariants

Observed pinned source `rust/crates/platform/documents/src/documents.rs:367` (`pub fn list_documents(`): The Documents owner exposes an explicit list function independent of preview, upload and correction operations.

**Revision 101: retention, search, format profiles and staged recovery.** Preserve issued editions, exact typed fields and current access decisions across editing, indexing, portability and rendering. A search index only yields candidates. Recheck current scope before returning any hit, snippet, facet or continuation. Keep placeholder extraction separate from reviewed fields, and expose which source range was actually searched.

**Protect originals and disclosures:** hold applicability and current edition must be rechecked before irreversible disposal. A release is not disposal approval. Redaction creates a separate edition and is verified on the actual output, including auxiliary text and metadata. An archive with correct member count and matching bytes may still fail relationship equivalence. Separate stage, restore qualification and active rollover; a failed check leaves serving state unchanged.

**Build order:** typed fields and rendering profiles → draft collaboration and edition anchors → provenance and verification → permission-safe index/search → retention/hold/archive/redaction → portable profiles and accessibility → bounded diagnostics. Document contracts consume owner authorization, proof and provider results; they never mint them. The named format profiles are implementation interfaces, not statements of current licensing, legal compliance or conformance certification.

**Revision 100: versioned document ingest, review, issue and delivery.** Separate immutable document edition, content reference and metadata. A filename, checksum, template preview, OCR output or queued delivery proves only its own observation. A qualified document is bound to complete bytes and scoped owner receipt; issue binds an approved exact edition and numbering allocation; publication and delivery each require independent evidence.

**Migration and ownership:** retain legacy document-service shapes, type tokens, duplicate behavior, limits, soft-delete and placeholder extraction in their compatibility boundary. Stage new provider-backed paths alongside them. Preserve original document/edition IDs, content and attachments and compare independently verified bytes and owner relationships before promotion. Use Current Security/Access Control and Tenancy outcomes for scope, Offline Sync for replication, Storage adapters for durability, and the originating domain for business/financial meaning.

**Build sequence:** foundation and ports → registry, schema and classification → ingest/content and attachment readback → template/composition/render → versioned approval/numbering/issuance → extraction review and audience-bound delivery. Test cancelled and lost-reply paths using original operations. No resource exhaustion, missing part or provider acceptance may silently promote grade. These are design contracts; the new source files are not present at this pin.

Revision 64 source observation at 2187ba166dcc (blob 32258891844eb91d8d1ea168ddf99a44f4ff95ae): Documents provides uploads, views, linking and a compatibility OCR route in a single pinned documents module.

Proposed qualified behavior: Establish original and derivative evidence, provenance and scope, distinct approval and recipient disclosure receipts. Placeholder OCR cannot qualify records.

Revision 43 source observation at 2187ba166dcc (blob 32258891844eb91d8d1ea168ddf99a44f4ff95ae): Current document implementation carries bytes as base64, uses extension classification and produces placeholder OCR.

Proposed protected behavior: Require decoder-verified evidence, versioned separate derivatives and per-recipient disclosure; document existence does not authorize sharing.

Revision 20, source observation at 2187ba166dcc (Git blob 32258891844eb91d8d1ea168ddf99a44f4ff95ae): The preserved design is supplemented by the current module's decoded-bytes and OCR evidence distinctions.

Proposed protected behavior: Use AwaitingBytes, BytesVerified, ExtractionPending, CandidatesReady, Reviewed and Revoked states under scope and expected revision. Interrupted upload or offline capture remains provisional. Authorization must be rechecked for previews, extracted text, attachments and exports. Move extracted draft values to the owning domain only with explicit review, preserving lineage.

Treat checksum, authorized projection, prepared bytes and released package as distinct facts. Revocation blocks future release, not historical audit.

Reconciliation rule: Each document listing entry retains exact record identity, edition and observed artifact provenance; a list result cannot establish rendered or externally accepted document.

# Integration

```text
qualified scoped projection
   ↓
document rendition and custody
   ↓
authorized publication and delivery
```

# Scalability

No semantic limit is imposed on the legitimate number of scoped records or operations supported by this design. Bound working-set size, staged bytes and concurrent tasks by explicit policy; unfinished work has an incomplete state.

# Determinism

Bind version, exact inputs and stable operation identity before effects; resolve equivalent retries to the original qualified result.

# Resource safety

Use bounded, restartable work. Clean up temporary state without deleting committed evidence; do not emit sensitive bytes in logs.

# Errors

Separate refusal, conflict, incomplete evidence and unknown outcome. Preserve existing caller compatibility and do not infer commit from timeout.

# Serialization

Encode scoped document/page, exact quantities and provenance, independent evidence kind, exact source version and owner receipt.

Use versioned source/edition IDs, authorized scope and policy cut, explicit completeness and proof type. Encode Money as exact decimals with currency; do not place raw protected data in traces.

Protected representation: Represent receipt image content, text spans, exact proposed Money and redacted exports independently. Do not overwrite the source revision on correction.

Use the declared versioned owner formats. Keep stable IDs, exact typed values and immutable evidence references; a projection is not a replacement for originals.

# Testing

File-specific proposed acceptance (NotRun): List two synthetic document IDs with same title but distinct editions and only one with observed artifact evidence; preserve both and mark missing artifact unresolved.

**Revision 101 proposed acceptance register.** New scenarios below are NotRun.

- **DOC101-01 (NotRun).** Given: Export a typed exact amount and documents with absent, null, withheld and explicit zero fields. Expected: Exact decimal round-trips; each field state remains distinct and unsupported required meaning prevents qualification.

- **DOC101-02 (NotRun).** Given: A provider renders five of six expected pages but returns a downloadable prefix. Its internal completion signal is positive. Expected: Mark incomplete and do not publish as final. Confirm layout and reading order only from the actual complete artifact.

- **DOC101-03 (NotRun).** Given: A file decodes under its format profile but the recipient adapter would round a mandatory exact decimal field. Expected: Reject qualified conversion or return a clearly scoped loss report; do not mutate original amounts.

- **DOC101-04 (NotRun).** Given: Two editors change the same reviewed amount from one draft base and a separate annotation was anchored to the old edition. Expected: Surface a reviewable merge conflict, keep original unchanged, and treat the old annotation anchor separately from the new edition.

- **DOC101-05 (NotRun).** Given: Two required signers return results attached to different editions, and the offline reader cannot obtain a live status required by policy. Expected: No full-grade result; preserve version mismatch and unknown live status without marking valid or invalid beyond checked facts.

- **DOC101-06 (NotRun).** Given: A Book member loses access between search pages. A stale index still has text, highlighted terms and counts. Expected: Reauthorize continuation. Refuse or omit restricted rows, snippets and counts; the old index never restores visibility.

- **DOC101-07 (NotRun).** Given: An approved candidate for disposal receives a durable hold just before the storage operation. A later release arrives without disposal approval. Expected: Prevent disposal at commit guard. Release does not itself grant disposal; preserve original record and new decision history.

- **DOC101-08 (NotRun).** Given: A portable restore has the expected number of members and valid observed bytes, but an attachment points to another document edition. Expected: Fail exact lineage equivalence; keep stage isolated and serving originals untouched.

- **DOC101-09 (NotRun).** Given: A derivative looks redacted on screen but restricted text remains in its accessible text layer or metadata. Expected: Fail derivative verification and block publication; preserve the authorized original separately.

- **DOC101-10 (NotRun).** Given: An exported invoice passes its declared mapping checks but has no external acceptance or delivery receipt. Expected: Return scoped format/mapping result only. Do not claim delivery, filing, settlement or ledger posting.

- **DOC101-11 (NotRun).** Given: A localized rendition visually formats the correct underlying amount, but tagged output reads a table's values before row headings. Expected: Preserve canonical value and mark accessibility incomplete; valid PDF syntax is not conformance evidence.

- **DOC101-12 (NotRun).** Given: A backend acknowledgement is lost, and the diagnostic observer has no permission to inspect private recipient details. Expected: Report unknown with safe correlation and reconcile original operation. No duplicated write or sensitive trace data.

**Revision 100 proposed acceptance register.** Existing tests are regression evidence; these scenarios are NotRun.

- **DOC100-01 (NotRun).** Given: A Book contains two document IDs referring to identical bytes, and a separate Book's attachment shares the same content reference. Expected: Preserve identity, edition and permissions separately; never use matching content as authority to disclose the other attachment.

- **DOC100-02 (NotRun).** Given: The repository commits a document and its exact content link, but the upload response is lost. Expected: Re-read the original scoped operation and return the matching receipt. Do not create a second instance on retry.

- **DOC100-03 (NotRun).** Given: A proposed definition references an unavailable parent edition; the existing definition still resolves. Expected: Keep the proposed revision staged and reject activation without changing existing resolution.

- **DOC100-04 (NotRun).** Given: An authorized reclassification restricts a previously visible attachment, while a stale index and preview still exist. Expected: Current access check prevents search, preview and link disclosure; old render success does not grant read or export.

- **DOC100-05 (NotRun).** Given: A required amount has explicit zero in one edition and is absent, redacted or null in others. Expected: Preserve all states and reject any nonqualifying required value. No silent default or false financial validation.

- **DOC100-06 (NotRun).** Given: A valid preview exists, but a later final render is interrupted and input edition changes. Expected: Preview remains marked preview. No final issued artifact, and an approval scoped to the prior edition cannot carry over.

- **DOC100-07 (NotRun).** Given: A file's suffix suggests PDF, but the bounded selected parser does not confirm the format. Expected: Preserve legacy suffix classification as compatibility metadata only. Qualified ingestion refuses unsupported/contradictory media.

- **DOC100-08 (NotRun).** Given: Resuming an upload repeats an exact verified chunk, then sends changed bytes into an already accepted range. Expected: Exact repeat is idempotent. Conflicting overlap is refused and no durable complete document is advertised.

- **DOC100-09 (NotRun).** Given: Two issuers each allocate display number 42 in distinct series; one reply is lost. Expected: The namespace keeps the allocations distinct. Read original operation to recover the issued number without allocating again.

- **DOC100-10 (NotRun).** Given: Edition A is issued and approved. Editing it creates edition B and an existing retrieval makes A readable under current authority. Expected: Preserve A and its approval unchanged. B remains separate and requires applicable approval/issue evidence; no silent publishing.

- **DOC100-11 (NotRun).** Given: A provider returns placeholder OCR with a number; a later scoped review corrects that field using original source evidence. Expected: Persist both observation and reviewed value with exact source/engine provenance. Never promote placeholder text to a verified accounting fact.

- **DOC100-12 (NotRun).** Given: A delivery provider accepts a package for an authorized recipient but never returns delivery receipt. Expected: Show accepted, not delivered; retain exact audience and edition and retry only through the original request contract.

Proposed acceptance IDs DOX04, DOX06, DOX07, DOX12 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs DX01, DX04, DX05, DX06 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs IE07, IE08, IE09, IE10, IE11 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Use the detailed acceptance and compatibility cases below. Observe owner state independently and include one realistic refusal. Proposed cases remain NotRun.


---

[Original pinned companion retained verbatim above.]
---

## Revision 13: scoped renditions and export package

The [document path](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/documents/src/documents.rs#L145) derives a checksum from submitted content bytes; [scoped download](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/documents/src/documents.rs#L260) reads a held record. Retain those legacy paths. A checksum or document link does not establish disclosure eligibility, schema completeness, file publication or recipient delivery.

Input: approved Book projection, edition ID and owner evidence, current actor and recipient/channel scope, requested container profile, and authorized field/attachment identity set. Separate three kinds: an on-screen authorized projection, an explicitly requested export of permitted records, and an immutable issued rendition. Retain canonical source bytes under their owner; generate a derivative for restricted disclosure. Never zip the original package and attempt to hide fields only in the viewer.

Stages: qualify access before source reads; compute permitted projection before rendering; render isolated bytes; recursively enumerate entries and embedded representations using the approved export profile; verify serialized content, permitted inventory, exact amount representation and digest; recheck scope and intended recipient at release; write an immutable scoped package receipt. If any format cannot prove removal of unapproved content or metadata, refuse it rather than deliver partial success. Restricted values must not appear in filename, thumbnail, metadata, preview/search index, links, comments, earlier versions, totals that reveal a restricted component, or nested attachments. Do not include unrelated raw logs or source workbooks by default.

In a delayed export current authorization must still hold when the package becomes downloadable and when it is fetched. Cache by the exact audience/scope, edition, projection and policy revision; on mismatch do not serve shared bytes as a shortcut. Scope denied, artifact missing and publication incomplete are distinct for authorized operators but must not disclose other Books' existence to an unauthorized actor. On failure before release retain only policy-permitted private diagnostics; no link becomes visible. For cross-owner transitions see [Reporting](../../domains/reporting/REPORTING-DESIGN.md).


---

## Revision 43: bytes, derivatives, authorized release

**Identity.** Record stable scoped DocumentId plus immutable content version/digest, decoded length, declared extension, verified format verdict and parser-policy version. Duplicate content within the same scope may reuse physical storage only with matching integrity, retention and authorization; never disclose the existence of other scoped copies. Create OCR, preview and redaction as separate immutable derivatives pinned to original digest and processing version. A permitted derivative must not contain restricted identifiers in metadata or links. Treat digest as integrity evidence, not a permission token or verified issuer.

**Release and restore.** Build recipient-specific manifest from authorized representation, excluding both restricted content and side channels such as filename, thumbnail, OCR text and counts that imply hidden attachment membership. Recheck current purpose and actor/recipient authorization before final release and resume. Reading a shared package never enrolls writer or imports content by itself. Preserve legacy receipt and visible history without upgrading source status. Restore in isolation, read back bytes and manifest, apply deletion and privacy decisions, then separately authorize writer activation. Old readers unable to preserve new receipts stay fenced. DX01, DX04–DX06, DX08, DX12 and DX14 are proposed fixtures, not release qualification.
