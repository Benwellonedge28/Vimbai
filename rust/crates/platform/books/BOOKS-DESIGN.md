Worked for 1m

### VIMBAI BOOKS — Comprehensive System Design Specification

Proposed crate: `rust/crates/platform/books/` Proposed package: `vimbai_books` Target design readiness: D4 Implementation language: Safe Rust Architectural classification: Universal Book infrastructure

### 1\. Purpose

Vimbai Books shall provide the universal infrastructure governing every existing and future Book type throughout Vimbai.

It shall encompass Book identity, registration, configuration, lifecycle, capability activation, ownership references, encrypted file formats, Book collections, snapshots, backup, restoration, portability and independent verification.

The fundamental architectural principle shall be:

One Book engine. One universal encrypted container specification. Extensible Book types. Independent ownership, security and recoverability for every Book.

The Books crate shall not replace the ledger, accounting, documents, security, tenancy, identity, database or other authoritative components. It shall integrate their capabilities through explicitly defined contracts.

### 2\. Repository discovery and verified architectural constraints

Repository: [Benwellonedge28/Vimbai](https://github.com/Benwellonedge28/Vimbai?utm_source=chatgpt.com)

Inspected commit: `e91faae45fd306a5a144123cf024498ad7f4418f`

The repository inspection confirms that `rust/crates/platform/books/` does not currently exist and is not registered in the Rust workspace.

However, Book-related functionality already exists elsewhere. The new crate must consolidate appropriate existing responsibilities rather than create competing implementations.

### 2.1 Existing repository evidence

| Existing component             | Verified finding                                                        |
| ------------------------------ | ----------------------------------------------------------------------- |
| rust/Cargo.toml                | No independent Books workspace member                                   |
| platform/tenancy/src/lib.rs    | Owns organisations, membership and Book access decisions                |
| platform/tenancy/src/access.rs | Uses existing Book functionality from offline-sync                      |
| platform/offline-sync/         | Provides Book-related functions referenced by tenancy                   |
| common/src/lib.rs              | Existing shared money, identifiers, hashes, dates and ledger primitives |
| kernel/ledger-core/            | Sole posting authority under ADR-002                                    |
| kernel/ledger-services/        | Financial integrity and ledger-facing services                          |
| platform/documents/            | Existing document infrastructure                                        |

### 2.2 Mandatory architectural decisions

The design must comply with the following existing decisions.

[ADR-002 — Ledger authority](https://github.com/Benwellonedge28/Vimbai/blob/e91faae45fd306a5a144123cf024498ad7f4418f/docs/decisions/ADR-002-ledger-authority.md?utm_source=chatgpt.com)

The Books crate must never implement independent posting, journal balancing, financial reversal or ledger hash-chain logic.

[ADR-010 — Tenancy](https://github.com/Benwellonedge28/Vimbai/blob/e91faae45fd306a5a144123cf024498ad7f4418f/docs/decisions/ADR-010-tenancy.md?utm_source=chatgpt.com)

A Book belongs to exactly one organisation or none. The existing tenancy access rule remains authoritative. Book collections must not change organisational ownership or silently widen access. Detaching a Book from an organisation is not an authorised operation under this decision.

[ADR-014 — Nothing business-specific is code](https://github.com/Benwellonedge28/Vimbai/blob/e91faae45fd306a5a144123cf024498ad7f4418f/docs/decisions/ADR-014-nothing-business-specific.md?utm_source=chatgpt.com)

Book-specific variation must primarily be represented as data rather than hardcoded business branches.

This also corrects the earlier proposed architecture: Vimbai must not introduce industry-specific profiles or dashboards prohibited by this ADR. Book types and industry profiles are not the same thing.

[ADR-015 — Ledgers created when needed](https://github.com/Benwellonedge28/Vimbai/blob/e91faae45fd306a5a144123cf024498ad7f4418f/docs/decisions/ADR-015-ledgers-created-when-needed.md?utm_source=chatgpt.com)

Book initialisation may coordinate approved accounting defaults, but account creation during posting remains an authoritative financial operation.

### 2.3 Existing Book implementation inside offline-sync

The inspection of the actual `rust/crates/platform/offline-sync/src/sync.rs` source revealed that Vimbai already has foundational Book functionality.

The existing implementation declares the following record kinds:

```rust
pub const BOOK: RecordKind =
    RecordKind::new("SyncBook", "OWNS_SYNC_BOOK");

pub const MEMBERSHIP: RecordKind =
    RecordKind::new("SyncMembership", "OWNS_SYNC_MEMBERSHIP");

pub const DEVICE: RecordKind =
    RecordKind::new("SyncDevice", "OWNS_SYNC_DEVICE");

pub const ENTRY: RecordKind =
    RecordKind::new("SyncEntry", "OWNS_SYNC_ENTRY");

pub const METADATA: RecordKind =
    RecordKind::new("SyncMetadata", "OWNS_SYNC_METADATA");
```

The existing source describes the following capabilities:

| Capability         | Existing behaviour                                   |
| ------------------ | ---------------------------------------------------- |
| Book creation      | Five predefined tiers                                |
| Book ownership     | Creator becomes owner                                |
| Encryption         | Server receives encrypted entries                    |
| Key privacy        | Server does not receive the Book's plaintext key     |
| Invitations        | Recipient-wrapped encryption keys                    |
| Membership         | Active and pending membership                        |
| Roles              | Owner, admin, treasurer, bookkeeper, viewer, auditor |
| Device management  | Book-associated devices                              |
| Synchronisation    | Push and pull encrypted entries                      |
| Idempotency        | Duplicate entry identifiers skipped                  |
| Checkpoints        | Device high-water marks                              |
| Metadata conflicts | Client-timestamp-based last-write-wins               |
| Audit history      | Append-only Book activity records                    |

The five currently declared Book tiers are:

```text
personal
household
group
business
nonprofit
```

These must be preserved through compatibility mappings when introducing an extensible Book type registry.

The new Books crate must therefore be an architectural extraction and expansion of existing Book functionality, not an unrelated second Book system.

[Existing Book synchronisation source](https://github.com/Benwellonedge28/Vimbai/blob/e91faae45fd306a5a144123cf024498ad7f4418f/rust/crates/platform/offline-sync/src/sync.rs?utm_source=chatgpt.com)

### PART I — FOUNDATIONAL ARCHITECTURE

### 3\. Institutional objectives

Vimbai Books shall support:

* Individuals.

* Households.

* Families.

* Communities.

* Independent professionals.

* Sole traders.

* Partnerships.

* Companies.

* Cooperatives.

* Non-profit organisations.

* Charities.

* Foundations.

* Trusts.

* Estates.

* Financial institutions.

* Governments.

* Municipalities.

* International organisations.

* Multinational organisations.

* Future and user-defined Book types.

Every Book shall remain an independently identifiable financial and information-management environment.

A Book may operate locally, collaboratively, through self-hosted infrastructure, through managed infrastructure or within a federated deployment.

### 4\. Fundamental guarantees

| Guarantee          | Requirement                                                  |
| ------------------ | ------------------------------------------------------------ |
| Sovereignty        | Users retain control of their Books                          |
| Confidentiality    | Unauthorised parties cannot read protected content           |
| Integrity          | Unauthorised modifications are detectable                    |
| Authenticity       | Provenance can be independently verified                     |
| Atomicity          | Book operations preserve transactional consistency           |
| Durability         | Committed information survives supported failures            |
| Isolation          | One Book cannot compromise another                           |
| Recoverability     | Books can be restored from verified backups                  |
| Portability        | Books can move between supported environments                |
| Immutability       | Authoritative financial history cannot be silently rewritten |
| Extensibility      | New Book types require no fundamental engine redesign        |
| Determinism        | Canonical representations are reproducible                   |
| Idempotency        | Repeated operations do not create unintended duplicates      |
| Offline-first      | Core operations do not require permanent connectivity        |
| Resilience         | Component failures are contained                             |
| Interoperability   | Authorised information can be exchanged                      |
| Resource awareness | Operations adapt to available resources                      |
| Longevity          | Historical formats remain recoverable                        |
| Privacy            | External storage does not receive plaintext Book contents    |

### 5\. Architectural position

Vimbai applications

Mobile · Desktop · Web · Self-hosted

Application orchestration

### vimbai_books

Book registry

Book lifecycle

Configuration

Capabilities

Containers

Collections

Snapshots

Backup

Restoration

Portability

Verification

Migration

Tenancy

Identity

Security

Documents

Offline-sync

Database

Ledger services

Business domains

Common

Conceptual integration architecture. Actual dependency directions must be reconciled to avoid cyclic dependencies.

### 6\. Responsibility boundaries

| Component       | Authoritative responsibility                                  |
| --------------- | ------------------------------------------------------------- |
| Books           | Book identity, definitions, lifecycle and portable containers |
| Common          | Shared foundational primitives                                |
| Ledger-core     | Financial posting, balancing, reversal and ledger integrity   |
| Ledger-services | Ledger-facing integrity and financial services                |
| Accounting      | Accounting policies and business orchestration                |
| Documents       | Document lifecycle, rendering and archival                    |
| Tenancy         | Organisation ownership and access boundaries                  |
| Identity        | Authoritative user and service identities                     |
| RBAC            | Role-based permissions                                        |
| ABAC            | Attribute-based permissions                                   |
| Security        | Security policy and authoritative decisions                   |
| Offline-sync    | Synchronisation protocols and transport                       |
| Database        | Durable persistence and transactions                          |
| Events          | Event infrastructure                                          |
| Notifications   | Notification delivery                                         |
| Workflow        | Business workflow execution                                   |
| Multimodal      | OCR and recognition                                           |
| Intelligence    | Reasoning and analytical assistance                           |
| Monetisation    | Commercial entitlements and subscription policies             |
| Application     | Cross-component use cases                                     |

The Books crate shall own the Book abstraction, not every capability accessible through a Book.

### PART II — COMPREHENSIVE DIRECTORY STRUCTURE

### 7\. Root structure

```text
rust/crates/platform/books/
├── AGENTS.md
├── Cargo.toml
├── README.md
├── BOOKS-DESIGN.md
├── CHANGELOG.md
│
├── src/
│   ├── lib.rs
│   ├── foundation/
│   ├── contracts/
│   ├── registry/
│   ├── types/
│   ├── capabilities/
│   ├── configuration/
│   ├── lifecycle/
│   ├── ownership/
│   ├── organisation/
│   ├── membership/
│   ├── policies/
│   ├── components/
│   ├── provisioning/
│   ├── relationships/
│   ├── navigation/
│   ├── container/
│   ├── collections/
│   ├── snapshots/
│   ├── backup/
│   ├── restoration/
│   ├── portability/
│   ├── verification/
│   ├── migration/
│   ├── synchronisation/
│   ├── concurrency/
│   ├── security/
│   ├── recovery/
│   ├── retention/
│   ├── resources/
│   ├── observability/
│   ├── compatibility/
│   ├── diagnostics/
│   └── errors/
│
├── catalog/
│   ├── book_types/
│   ├── capabilities/
│   ├── defaults/
│   ├── container_profiles/
│   └── migrations/
│
├── specifications/
│   ├── vbook/
│   ├── vbooks/
│   ├── vbackup/
│   ├── vdelta/
│   ├── vdoc/
│   └── vtemplate/
│
├── tests/
├── benches/
├── fixtures/
└── docs/
```

All directories below `src/` shall contain appropriate Rust module declarations. The proposed names are subject to existing repository conventions and dependency reconciliation.

### 8\. Foundation

```text
src/foundation/
├── mod.rs
├── book.rs
├── identity.rs
├── book_type.rs
├── descriptor.rs
├── reference.rs
├── scope.rs
├── ownership.rs
├── state.rs
├── revision.rs
├── generation.rs
├── checkpoint.rs
├── invariants.rs
└── capabilities.rs
```

### File responsibilities

| File            | Responsibility                        |
| --------------- | ------------------------------------- |
| book.rs         | Universal Book aggregate              |
| identity.rs     | Book-specific identity semantics      |
| book_type.rs    | Extensible type identifiers           |
| descriptor.rs   | Book description and metadata         |
| reference.rs    | References to Books                   |
| scope.rs        | Book-scoped operation context         |
| ownership.rs    | References to authoritative ownership |
| state.rs        | Book lifecycle state                  |
| revision.rs     | Book configuration revisions          |
| generation.rs   | Book generation and recovery lineage  |
| checkpoint.rs   | Consistent Book snapshot references   |
| invariants.rs   | Book-level invariants                 |
| capabilities.rs | Book capability declarations          |

Shared identifiers, money, hashing and timestamps must reuse existing common primitives.

### 9\. Contracts

```text
src/contracts/
├── mod.rs
├── book_repository.rs
├── transaction.rs
├── component_provider.rs
├── snapshot_provider.rs
├── content_provider.rs
├── storage_provider.rs
├── encryption_provider.rs
├── key_provider.rs
├── signing_provider.rs
├── identity_provider.rs
├── tenancy_provider.rs
├── authorization_provider.rs
├── ledger_provider.rs
├── document_provider.rs
├── entitlement_provider.rs
├── synchronisation_provider.rs
├── event_provider.rs
├── resource_provider.rs
└── verification_provider.rs
```

These contracts shall describe what Books requires from existing components.

They must not duplicate published repository contracts or create unnecessary alternative interfaces.

External API and interoperability contracts must follow the existing root `contracts/` conventions identified in ADR-003.

### 10\. Dynamic Book registry

```text
src/registry/
├── mod.rs
├── registration.rs
├── discovery.rs
├── resolution.rs
├── definitions.rs
├── namespaces.rs
├── versioning.rs
├── validation.rs
├── dependencies.rs
├── activation.rs
├── deprecation.rs
├── compatibility.rs
└── migration.rs
```

The existing five-tier allowlist shall evolve into a versioned, extensible registry.

A Book type definition should declare its identity, supported capabilities, configuration requirements, lifecycle rules, default settings and compatible schema versions.

The registry must support future Book types without requiring modifications to existing type definitions.

### 11\. Universal Book types

```text
src/types/
├── mod.rs
├── definition.rs
├── descriptor.rs
├── validation.rs
├── extension.rs
├── resolution.rs
└── compatibility.rs

catalog/book_types/
├── personal/
├── household/
├── family/
├── community/
├── sole_trader/
├── partnership/
├── company/
├── cooperative/
├── nonprofit/
├── charity/
├── foundation/
├── trust/
├── estate/
├── government/
├── municipality/
├── financial_institution/
├── international_organisation/
└── custom/
```

Each Book type definition may follow a declarative structure such as:

```text
personal/
├── definition.json
├── capabilities.json
├── configuration_schema.json
├── lifecycle_profile.json
├── navigation_profile.json
├── compatibility.json
└── migrations/
```

This is preferable to implementing a separate Rust engine for every Book type.

Type-specific Rust code should exist only when a genuinely distinct Book invariant cannot be represented declaratively.

No industry-specific dashboards or industry profiles prohibited by ADR-014 shall be introduced.

### 12\. Legacy Book type compatibility

| Existing tier | Proposed treatment                                                    |
| ------------- | --------------------------------------------------------------------- |
| personal      | Preserve Personal Book compatibility                                  |
| household     | Preserve Household Book compatibility                                 |
| group         | Preserve legacy Group identity; allow approved migration to Community |
| business      | Preserve legacy Business identity; allow explicit classification      |
| nonprofit     | Preserve Non-profit Book compatibility                                |

An existing Business Book must not automatically become a Company Book. Its actual organisational structure may instead be a sole trader, partnership or another legal form.

Existing identifiers and financial history must survive classification changes.

### PART III — BOOK CAPABILITIES AND MANAGEMENT

### 13\. Capability engine

```text
src/capabilities/
├── mod.rs
├── definition.rs
├── registry.rs
├── resolution.rs
├── activation.rs
├── deactivation.rs
├── dependencies.rs
├── compatibility.rs
├── entitlements.rs
├── availability.rs
├── constraints.rs
└── validation.rs
```

Capabilities shall be dynamically resolved from Book configuration, installed components, deployment resources, authoritative permissions and commercial entitlements.

### Illustrative Book capability resolution

Accounting

Documents

Budgeting

Payroll

Taxation

Assets

Equity

Reporting

Multimodal

Intelligence

Audit

Treasury

Capability resolver

Book definition + permissions + deployment + entitlements

The Book type alone must not grant access to restricted capabilities.

For example, Personal Basic must not automatically gain paid budgeting and analysis functionality merely because the Personal Book definition supports those capabilities.

### 14\. Book configuration

```text
src/configuration/
├── mod.rs
├── settings.rs
├── preferences.rs
├── defaults.rs
├── inheritance.rs
├── overrides.rs
├── revisions.rs
├── validation.rs
├── compatibility.rs
└── resolution.rs
```

Book-specific settings may reference functional currency, reporting currencies, fiscal calendar, accounting framework, chart-of-accounts configuration, dimensions, measures, document settings, language, time zone, retention and resource policies.

The Books crate shall not independently implement these underlying financial or regulatory policies.

### 15\. Lifecycle

```text
src/lifecycle/
├── mod.rs
├── states.rs
├── transitions.rs
├── creation.rs
├── activation.rs
├── suspension.rs
├── reactivation.rs
├── closure.rs
├── reopening.rs
├── archival.rs
├── restoration.rs
├── disposal.rs
├── guards.rs
└── evidence.rs
```

Provisioning

Initialising required components

Active

Normal authorised operation

Restricted

Limited operations under policy

Closed

Normal new operations disabled

Archived

Preserved historical Book

Restoration, reactivation and lawful disposal require separate authorised transitions.

Closing a Book is distinct from closing an accounting period.

Book lifecycle operations must never silently remove or modify authoritative financial entries.

### 16\. Ownership and organisation

```text
src/
├── ownership/
│   ├── mod.rs
│   ├── ownership_reference.rs
│   ├── administration.rs
│   ├── succession_request.rs
│   ├── continuity.rs
│   └── evidence.rs
│
└── organisation/
    ├── mod.rs
    ├── affiliation.rs
    ├── organisation_reference.rs
    ├── attachment_request.rs
    ├── boundaries.rs
    └── validation.rs
```

The authoritative organisation and membership model remains in tenancy.

The Books crate must preserve ADR-010:

* A Book belongs to one organisation or none.

* Attaching a Book requires the relevant authoritative rights.

* Organisation membership controls access to organisation-owned Books.

* Collections do not establish ownership.

* Detachment must not be introduced without an approved architectural change.

Ownership succession must also respect the existing owner-protection rules. Any proposed change to those rules requires explicit approval.

### 17\. Membership

```text
src/membership/
├── mod.rs
├── membership_reference.rs
├── participants.rs
├── invitation_request.rs
├── invitation_status.rs
├── key_delivery.rs
├── access_context.rs
├── membership_view.rs
└── compatibility.rs
```

Membership-related Book operations shall reuse authoritative tenancy, identity and access-control decisions.

Existing membership records in offline-sync must not be duplicated.

A Community Book may have members distributed across different countries, currencies, languages and time zones without changing the fundamental Book architecture.

### 18\. Policies

```text
src/policies/
├── mod.rs
├── references.rs
├── accounting.rs
├── jurisdiction.rs
├── security.rs
├── privacy.rs
├── retention.rs
├── portability.rs
├── backup.rs
├── sharing.rs
├── resolution.rs
└── validation.rs
```

These modules shall bind Books to authoritative policies supplied by the responsible components.

They shall not implement another accounting, legal, compliance or security-policy engine.

### 19\. Component management and provisioning

```text
src/
├── components/
│   ├── mod.rs
│   ├── descriptor.rs
│   ├── inventory.rs
│   ├── registry.rs
│   ├── dependencies.rs
│   ├── schema_versions.rs
│   ├── compatibility.rs
│   └── availability.rs
│
└── provisioning/
    ├── mod.rs
    ├── request.rs
    ├── plan.rs
    ├── validation.rs
    ├── initialisation.rs
    ├── checkpoints.rs
    ├── rollback.rs
    └── result.rs
```

Book creation shall coordinate the initialisation of required components through application orchestration.

Accounting defaults and control accounts must be established by the authoritative accounting components in accordance with ADR-015.

A partially provisioned Book must not appear as fully operational.

### 20\. Book relationships

```text
src/relationships/
├── mod.rs
├── relation.rs
├── relation_type.rs
├── references.rs
├── parent_child.rs
├── related_books.rs
├── validation.rs
└── evidence.rs
```

Book relationships may describe organisational association, related households, business relationships, historical lineage and consolidation references.

These relationships must not automatically grant access or create financial consolidation results.

### PART IV — UNIVERSAL ENCRYPTED BOOK FORMAT

### 21\. Proposed Vimbai file family

| Extension  | Purpose                                     |
| ---------- | ------------------------------------------- |
| .vbook     | Complete encrypted Book                     |
| .vbooks    | Collection of independently encrypted Books |
| .vbackup   | Encrypted backup package                    |
| .vdelta    | Encrypted incremental changes               |
| .vdoc      | Portable encrypted document                 |
| .vtemplate | Portable Book or document template          |

These extensions are proposed and must be formally registered and specified before release.

The Books crate shall own the shared portable-container envelope and Book-specific payload profiles. Document-specific payload semantics remain with the documents crate.

### 22\. Complete Book container structure

```text
src/container/
├── mod.rs
│
├── format/
│   ├── mod.rs
│   ├── identifier.rs
│   ├── version.rs
│   ├── profile.rs
│   ├── features.rs
│   ├── encoding.rs
│   └── compatibility.rs
│
├── envelope/
│   ├── mod.rs
│   ├── header.rs
│   ├── public_metadata.rs
│   ├── authenticated_metadata.rs
│   ├── key_slots.rs
│   ├── offsets.rs
│   └── validation.rs
│
├── manifest/
│   ├── mod.rs
│   ├── book_manifest.rs
│   ├── component_manifest.rs
│   ├── segment_manifest.rs
│   ├── dependency_manifest.rs
│   ├── integrity_manifest.rs
│   └── validation.rs
│
├── encryption/
│   ├── mod.rs
│   ├── profiles.rs
│   ├── provider.rs
│   ├── context.rs
│   ├── authenticated_data.rs
│   ├── chunk_encryption.rs
│   ├── chunk_decryption.rs
│   └── validation.rs
│
├── key_envelopes/
│   ├── mod.rs
│   ├── key_reference.rs
│   ├── password_slot.rs
│   ├── recipient_slot.rs
│   ├── device_slot.rs
│   ├── recovery_slot.rs
│   ├── institutional_slot.rs
│   ├── wrapping.rs
│   ├── rewrapping.rs
│   └── validation.rs
│
├── serialization/
│   ├── mod.rs
│   ├── canonical.rs
│   ├── encoder.rs
│   ├── decoder.rs
│   ├── records.rs
│   └── validation.rs
│
├── segments/
│   ├── mod.rs
│   ├── descriptor.rs
│   ├── component.rs
│   ├── records.rs
│   ├── binary_content.rs
│   ├── indexes.rs
│   └── validation.rs
│
├── chunking/
│   ├── mod.rs
│   ├── chunk.rs
│   ├── boundaries.rs
│   ├── addressing.rs
│   ├── sequence.rs
│   └── validation.rs
│
├── streaming/
│   ├── mod.rs
│   ├── reader.rs
│   ├── writer.rs
│   ├── buffering.rs
│   ├── random_access.rs
│   ├── resumable.rs
│   └── cancellation.rs
│
├── compression/
│   ├── mod.rs
│   ├── profiles.rs
│   ├── encoder.rs
│   ├── decoder.rs
│   └── resource_guards.rs
│
├── integrity/
│   ├── mod.rs
│   ├── chunk_integrity.rs
│   ├── segment_integrity.rs
│   ├── manifest_integrity.rs
│   ├── completeness.rs
│   └── container_integrity.rs
│
├── signatures/
│   ├── mod.rs
│   ├── signing_request.rs
│   ├── signature_manifest.rs
│   ├── signer_reference.rs
│   └── verification_evidence.rs
│
├── reader/
│   ├── mod.rs
│   ├── recognition.rs
│   ├── opening.rs
│   ├── unlocking.rs
│   ├── inspection.rs
│   ├── extraction.rs
│   └── closing.rs
│
├── writer/
│   ├── mod.rs
│   ├── creation.rs
│   ├── staging.rs
│   ├── segment_writer.rs
│   ├── finalisation.rs
│   └── atomic_publication.rs
│
└── compatibility/
    ├── mod.rs
    ├── version_detection.rs
    ├── legacy_reader.rs
    ├── feature_negotiation.rs
    └── migration.rs
```

### 23\. Internal container representation

### Vimbai Book Container

.vbook

Public technical envelope

Format identifier, version, cryptographic profile, key derivation parameters and wrapped keys

Encrypted manifest

Book identity, Book type, component inventory, schema versions, snapshot checkpoint and private metadata

Encrypted content segments

Ledger records

Domain records

Documents

Attachments

Book settings

Policy references

Audit evidence

Private indexes

Historical revisions

Sync checkpoints

Authenticated completeness and integrity information

Book type, financial information, ownership details and document contents remain encrypted.

All security-relevant public envelope fields must be authenticated.

The public envelope shall disclose only information necessary for safe format recognition and unlocking.

### 24\. Complete Book contents

A full Book container shall preserve all authorised, portable Book-scoped information needed for recovery.

This includes:

* Book identity and configuration.

* Authoritative financial records.

* Ledger integrity evidence.

* Chart-of-accounts configuration.

* Accounting policies.

* Domain records.

* Financial reporting definitions.

* Documents and attachments.

* Historical document revisions.

* Custom fields and dimensions.

* Relevant membership and permission references.

* Audit evidence.

* Synchronisation checkpoints.

* Component versions and migration requirements.

Global credentials, plaintext private keys, session tokens and unrelated organisation data must not be exported indiscriminately.

A Book export must not include another Book's confidential information merely because the Books belong to the same organisation.

### 25\. Cryptographic architecture

Vimbai shall own the container format specification but shall not invent its own cryptographic algorithms.

| Function                 | Proposed cryptographic approach                    |
| ------------------------ | -------------------------------------------------- |
| Authenticated encryption | XChaCha20-Poly1305 or approved AES-256-GCM profile |
| Password derivation      | Argon2id                                           |
| Content integrity        | Approved cryptographic hashes                      |
| Digital signatures       | Ed25519 or approved alternative                    |
| Recipient encryption     | Standard HPKE profiles                             |
| Randomness               | Cryptographically secure randomness                |
| Key management           | Independent Book and container keys                |
| Algorithm evolution      | Versioned cryptographic profiles                   |

The exact mandatory algorithm suite requires a dedicated cryptographic specification and review.

The format must prevent nonce reuse, algorithm downgrade, chunk substitution, unauthorised reordering, truncation and cross-container ciphertext substitution.

Safe Rust interfaces shall use approved cryptographic providers rather than independently implementing cryptographic primitives.

### 26\. Encryption key hierarchy

Book data-encryption key

Randomly generated and independently protected

Password-wrapped key

Recipient-wrapped key

Device-wrapped key

Recovery-wrapped key

Illustrative authorised unlocking mechanisms. Each key slot protects access to the relevant encryption key.

Users shall be able to configure supported unlocking mechanisms, including passwords, recovery keys, authorised devices, hardware security keys, recipient public keys and institutional recovery arrangements.

Vimbai must not maintain a universal master key capable of decrypting every user's Book.

Biometric authentication may unlock protected device credentials but must not directly become the encryption key.

Changing a password should ordinarily rewrap the protected key rather than re-encrypt the entire Book.

Revoking a recipient may require key rotation and re-encryption. It cannot revoke plaintext or keys that the recipient has already copied.

### 27\. Privacy and external storage

The encrypted Book shall be suitable for storage on memory cards, external drives, USB devices, third-party cloud services, email systems, messaging services and self-hosted servers.

Encrypted Book

Cloud storage

Memory card

USB drive

Messaging

Email

Private server

Authorised local decryption

External storage providers must not receive plaintext Book content.

However, external metadata such as filenames, file sizes, transfer times and storage account information may remain observable.

Optional opaque filenames, encrypted manifests and padding policies may reduce metadata exposure.

### 28\. Opening Vimbai files

Vimbai applications should register supported file extensions with their operating systems.

Opening a `.vbook` file should launch an appropriate Book inspection and unlocking experience.

The user shall be able to inspect format compatibility, unlock the Book, verify its integrity, open a read-only snapshot or import it through an authorised restoration operation.

The format specification should remain independently implementable for long-term data sovereignty.

Cryptographic security must depend on authorised keys, not on keeping the file format secret.

### PART V — BOOK COLLECTIONS

### 29\. Collection architecture

```text
src/collections/
├── mod.rs
├── collection.rs
├── identity.rs
├── descriptor.rs
├── manifest.rs
├── membership.rs
├── references.rs
├── encrypted_index.rs
├── encryption.rs
├── key_envelopes.rs
├── selective_access.rs
├── addition.rs
├── removal.rs
├── extraction.rs
├── verification.rs
├── streaming.rs
└── compatibility.rs
```

A `.vbooks` collection shall contain independently protected Books.

### Family.vbooks

Encrypted collection

Personal Book A

Personal Book B

Household Book

Family Trust Book

Family Company Book

Every Book retains independent encryption, ownership, access policies and financial records.

### 30\. Collection invariants

A collection must never:

* Merge the financial ledgers of its constituent Books.

* Automatically grant access to every contained Book.

* Override organisation ownership.

* Duplicate authoritative financial entries.

* Establish an independent consolidation engine.

* Require every Book to use the same password or encryption key.

The collection shall support selective extraction, unlocking, restoration, export and verification.

### PART VI — SNAPSHOTS, BACKUP AND RESTORATION

### 31\. Snapshots

```text
src/snapshots/
├── mod.rs
├── descriptor.rs
├── creation.rs
├── consistency.rs
├── checkpoints.rs
├── component_inventory.rs
├── immutable_view.rs
├── historical.rs
├── incremental.rs
├── verification.rs
└── history.rs
```

A Book snapshot shall represent a consistent view of its authorised components at a defined checkpoint.

Financial records, documents and domain records must not be combined from incompatible points in time without explicitly recording their consistency status.

Snapshot generation shall use authoritative database and component snapshot capabilities.

### 32\. Backup infrastructure

```text
src/backup/
├── mod.rs
├── definition.rs
├── policy.rs
├── manifest.rs
│
├── full/
│   ├── mod.rs
│   ├── creation.rs
│   ├── component_export.rs
│   └── verification.rs
│
├── incremental/
│   ├── mod.rs
│   ├── change_inventory.rs
│   ├── base_reference.rs
│   ├── generation.rs
│   └── verification.rs
│
├── differential/
│   ├── mod.rs
│   ├── base_snapshot.rs
│   ├── difference.rs
│   └── generation.rs
│
├── scheduling/
│   ├── mod.rs
│   ├── policy.rs
│   ├── requests.rs
│   └── checkpoints.rs
│
├── destinations/
│   ├── mod.rs
│   ├── provider.rs
│   ├── local.rs
│   ├── removable.rs
│   └── external.rs
│
└── verification/
    ├── mod.rs
    ├── completeness.rs
    ├── integrity.rs
    ├── chain.rs
    └── recoverability.rs
```

Scheduling and external transfer execution shall reuse appropriate runtime and integration capabilities.

### 33\. Backup strategies

| Strategy     | Description                                              |
| ------------ | -------------------------------------------------------- |
| Full         | Complete recoverable Book snapshot                       |
| Incremental  | Changes since the referenced backup checkpoint           |
| Differential | Changes since a designated full backup                   |
| Historical   | Preserved earlier Book state                             |
| Selective    | Explicitly scoped component backup                       |
| Collection   | Backup containing multiple independently protected Books |

Selective backups must clearly declare what they exclude and must not be represented as complete recoverable Books.

### 34\. Restoration infrastructure

```text
src/restoration/
├── mod.rs
├── request.rs
├── inspection.rs
├── plan.rs
├── compatibility.rs
├── authorization.rs
│
├── full/
│   ├── mod.rs
│   ├── staging.rs
│   ├── component_restore.rs
│   └── finalisation.rs
│
├── selective/
│   ├── mod.rs
│   ├── selection.rs
│   ├── dependencies.rs
│   └── restoration.rs
│
├── point_in_time/
│   ├── mod.rs
│   ├── checkpoint.rs
│   ├── chain_resolution.rs
│   └── reconstruction.rs
│
├── validation/
│   ├── mod.rs
│   ├── integrity.rs
│   ├── completeness.rs
│   ├── component_validation.rs
│   └── ledger_validation.rs
│
└── reconciliation/
    ├── mod.rs
    ├── identity_conflicts.rs
    ├── generation_conflicts.rs
    ├── existing_book.rs
    └── result.rs
```

Restoration must distinguish opening an existing Book, restoring a lost Book, importing a historical snapshot and creating an authorised independent copy.

An older backup must never silently overwrite newer committed financial history.

### 35\. Restoration process

Recognise

Validate the technical file envelope

Unlock

Authenticate and decrypt

Verify

Check integrity and completeness

Inspect

Resolve identity, versions and dependencies

Stage

Restore into an isolated environment

Validate

Ask authoritative components to verify records

Commit

Publish the restored Book safely

Reconcile

Establish correct synchronisation lineage

Financial restoration must use approved ledger recovery and verification mechanisms. It must not create a second posting implementation.

### PART VII — PORTABILITY AND INTEROPERABILITY

### 36\. Import, export and transfer

```text
src/portability/
├── mod.rs
├── package.rs
├── profiles.rs
│
├── export/
│   ├── mod.rs
│   ├── request.rs
│   ├── authorization.rs
│   ├── component_selection.rs
│   ├── manifest.rs
│   ├── streaming.rs
│   └── result.rs
│
├── import/
│   ├── mod.rs
│   ├── recognition.rs
│   ├── inspection.rs
│   ├── validation.rs
│   ├── compatibility.rs
│   └── result.rs
│
├── transfer/
│   ├── mod.rs
│   ├── device_transfer.rs
│   ├── external_storage.rs
│   ├── recipient_transfer.rs
│   ├── resumable.rs
│   └── verification.rs
│
└── interoperability/
    ├── mod.rs
    ├── format_profiles.rs
    ├── external_references.rs
    ├── mappings.rs
    └── compatibility.rs
```

Users shall be able to move Books between supported devices and deployment environments without depending on a central Vimbai cloud account.

Portability must preserve exact monetary values, identifiers, historical records and component dependencies.

### 37\. Migration from other systems

```text
src/migration/
├── mod.rs
├── request.rs
├── source_inventory.rs
├── mapping.rs
├── component_migration.rs
├── schema_migration.rs
├── version_migration.rs
├── validation.rs
├── reconciliation.rs
├── checkpoints.rs
├── rollback.rs
└── report.rs
```

The Books crate shall coordinate migration packages and Book-level migration state.

Actual recognition of scanned records belongs to multimodal. Document ingestion belongs to documents. Financial conversion and posting belong to the authoritative accounting and ledger components.

Original imported evidence must remain traceable.

### PART VIII — ALL DOCUMENTS SUPPORTED BY BOOKS

### 38\. Universal document integration

The Books crate shall support every document category discussed earlier without copying their schemas, templates, rendering engines or lifecycle implementations from `platform/documents/`.

```text
src/components/
└── document_component/
    ├── mod.rs
    ├── descriptor.rs
    ├── inventory.rs
    ├── snapshot.rs
    ├── export.rs
    ├── import.rs
    ├── relationships.rs
    ├── integrity.rs
    └── compatibility.rs
```

This component shall integrate the document inventory into Book snapshots, encrypted containers, backup, restoration and portability.

### 39\. Complete document families

| Document family          | Supported examples                                                                                                                                               |
| ------------------------ | ---------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Sales and commercial     | Quotations, estimates, pro forma invoices, sales orders, invoices, credit notes, debit notes, receipts, delivery notes, customer statements, refunds, warranties |
| Procurement              | Requisitions, RFQs, RFPs, RFIs, purchase orders, supplier invoices, goods received notes, tenders, bid evaluations, procurement contracts                        |
| Accounting               | Journal vouchers, payment vouchers, receipt vouchers, contra vouchers, ledgers, trial balances, financial statements, reconciliations, disclosures               |
| Inventory                | Stock transfers, adjustments, count sheets, valuation reports, material issues, warehouse receipts, batch and expiry records                                     |
| Human resources          | Employment contracts, appointment letters, employee records, payslips, payroll registers, timesheets, leave records, disciplinary records                        |
| Legal                    | NDAs, MOUs, partnership agreements, shareholder agreements, leases, loans, guarantees, powers of attorney, legal notices                                         |
| Governance               | Constitutions, trust deeds, founding documents, resolutions, minutes, share certificates, ownership registers, governance policies                               |
| Taxation                 | VAT/GST returns, income tax returns, withholding certificates, tax clearances, assessments, statutory submissions                                                |
| Banking and treasury     | Bank statements, payment instructions, remittance advice, loan schedules, guarantees, letters of credit, liquidity reports                                       |
| Assets                   | Asset registers, acquisitions, transfers, disposals, depreciation schedules, valuations, title deeds, maintenance records                                        |
| Budgeting                | Annual budgets, project budgets, forecasts, variance reports, business plans, feasibility studies                                                                |
| Manufacturing            | Bills of materials, work orders, production schedules, cost sheets, quality inspections, batch records                                                           |
| Logistics                | Packing lists, bills of lading, air waybills, certificates of origin, customs records, proof of delivery                                                         |
| Insurance and actuarial  | Policies, premiums, claims, reinsurance agreements, actuarial valuations, solvency reports                                                                       |
| Audit and compliance     | Audit reports, working papers, evidence, risk registers, compliance checklists, incident reports, recovery plans                                                 |
| Projects                 | Proposals, charters, statements of work, schedules, progress reports, change requests, handover records                                                          |
| Government               | Appropriations, expenditure warrants, public budgets, grants, debt reports, procurement and accountability reports                                               |
| Non-profit and community | Membership registers, contribution records, donation receipts, grant agreements, donor reports, beneficiary records                                              |
| Personal and household   | Personal statements, net-worth reports, household expenditure, school fees, utility bills, inheritance records, wills                                            |
| Administration           | Letters, memoranda, circulars, notices, policies, licences, permits, complaints, service requests                                                                |

Every registered document type in the universal documents registry should be portable through the Book container without requiring a separate Book-container implementation for that document type.

### 40\. Financial document preservation

Issued financial documents must retain their original reporting period, authoritative source checkpoint, currency, accounting framework, document revision and verification evidence.

Users shall be able to generate financial reports for any supported reporting interval without waiting for a period to close.

The Books crate preserves these documents and references. It does not calculate their financial results.

### PART IX — SYNCHRONISATION AND SECURITY

### 41\. Synchronisation integration

```text
src/synchronisation/
├── mod.rs
├── book_generation.rs
├── checkpoint.rs
├── change_manifest.rs
├── component_changes.rs
├── delta_package.rs
├── conflict_context.rs
├── reconciliation.rs
├── offline_import.rs
└── compatibility.rs
```

The existing offline-sync crate shall retain synchronisation protocols, device tracking, push/pull operations and transport responsibilities.

The Books crate shall provide the Book-level identity, container and snapshot information needed by synchronisation.

Existing last-write-wins metadata behaviour must be reviewed. It must not be extended to authoritative financial records, encryption policy, ownership or other security-critical Book state.

### 42\. Concurrency

```text
src/concurrency/
├── mod.rs
├── revision_guard.rs
├── generation_guard.rs
├── snapshot_guard.rs
├── restoration_guard.rs
├── migration_guard.rs
├── idempotency.rs
├── conflicts.rs
└── consistency.rs
```

Concurrent Book creation, configuration, export, restoration, membership changes and key rotation must preserve authoritative invariants.

Database locking, isolation and transaction implementations remain with the database infrastructure.

### 43\. Book security

```text
src/security/
├── mod.rs
├── access_context.rs
├── authorization_guard.rs
├── tenant_boundary.rs
├── container_policy.rs
├── export_policy.rs
├── import_policy.rs
├── key_access.rs
├── key_rotation.rs
├── key_revocation.rs
├── secure_staging.rs
├── sensitive_metadata.rs
├── untrusted_container.rs
├── downgrade_protection.rs
├── rollback_protection.rs
└── evidence.rs
```

### Threat model

| Threat                        | Required protection                              |
| ----------------------------- | ------------------------------------------------ |
| Stolen Book file              | Strong authenticated encryption                  |
| Incorrect password            | Secure key derivation and authentication failure |
| Modified ciphertext           | Authentication failure                           |
| Reordered chunks              | Authenticated sequence and context               |
| Truncated container           | Authenticated completeness verification          |
| Malicious import              | Strict parsing and resource guards               |
| Cross-tenant leakage          | Authoritative tenancy enforcement                |
| Stale backup overwrite        | Generation and checkpoint validation             |
| Revoked user                  | Future key-access restrictions and rotation      |
| Malicious cloud provider      | End-to-end encrypted storage                     |
| Device theft                  | Protected device credentials                     |
| Key loss                      | Optional user-controlled recovery                |
| Algorithm downgrade           | Authenticated cryptographic profiles             |
| Untrusted plugin or component | Explicit capability and trust validation         |

A compromised authorised device may expose decrypted data. File encryption cannot independently prevent every endpoint compromise.

### 44\. Independent verification

```text
src/verification/
├── mod.rs
├── format_verification.rs
├── envelope_verification.rs
├── manifest_verification.rs
├── content_verification.rs
├── signature_verification.rs
├── completeness_verification.rs
├── component_verification.rs
├── ledger_evidence.rs
├── backup_chain.rs
├── trust_status.rs
└── report.rs
```

The Books crate shall distinguish container integrity, signature validity, component completeness and financial correctness.

A valid encrypted container is not necessarily a financially correct Book.

Financial correctness must be established through the authoritative ledger and accounting verification mechanisms.

### PART X — RESILIENCE AND LONGEVITY

### 45\. Recovery

```text
src/recovery/
├── mod.rs
├── interrupted_export.rs
├── interrupted_import.rs
├── interrupted_backup.rs
├── interrupted_restoration.rs
├── interrupted_migration.rs
├── incomplete_container.rs
├── orphaned_staging.rs
├── damaged_content.rs
├── recovery_plan.rs
├── reconciliation.rs
└── recovery_report.rs
```

The system must support recovery from power loss, interrupted transfers, storage exhaustion, corrupted files, failed migrations and incomplete restoration operations.

Unauthenticated or corrupted financial records must never be silently accepted as recovered authoritative records.

### 46\. Retention and disposal

```text
src/retention/
├── mod.rs
├── policy_reference.rs
├── backup_retention.rs
├── snapshot_retention.rs
├── disposal_request.rs
├── legal_hold_reference.rs
├── eligibility.rs
└── evidence.rs
```

Book disposal must respect authoritative retention requirements, legal holds and financial-record preservation obligations.

Deleting an encryption key may render associated ciphertext unrecoverable, but it cannot guarantee deletion of previously exported keys or plaintext copies.

### 47\. Resource awareness

```text
src/resources/
├── mod.rs
├── hardware_capabilities.rs
├── memory_budget.rs
├── storage_budget.rs
├── processing_budget.rs
├── streaming.rs
├── backpressure.rs
├── cancellation.rs
├── degradation.rs
└── validation.rs
```

| Deployment                  | Expected operation                                                 |
| --------------------------- | ------------------------------------------------------------------ |
| Low-resource offline device | Incremental processing and limited memory usage                    |
| Smartphone                  | Local encrypted Books and removable-storage backup where supported |
| Desktop                     | Large exports, imports and restoration                             |
| Small server                | Multiple independently managed Books                               |
| Enterprise                  | Concurrent and distributed processing                              |
| Government                  | Large-scale, policy-controlled Book infrastructure                 |
| Federation                  | Independently governed Books and controlled exchange               |

The format shall support streaming, chunk-based encryption, random-access reading, lazy loading, resumable transfers and configurable resource limits.

No arbitrary hardcoded Book count, transaction count, file size or collection size shall define the architecture.

### 48\. Long-term format compatibility

The container specification shall support explicit format versions, cryptographic profiles, feature negotiation, component schema versions, backward-compatible readers and approved migration mechanisms.

Unsupported critical features must cause a safe refusal rather than partial interpretation.

The long-term objective is to preserve recoverability across generations of hardware, operating systems and Vimbai releases.

No cryptographic algorithm should be assumed secure forever.

### PART XI — USER EXPERIENCE

### 49\. Universal Book workspace

### My Books

Personal

Local Book

Household

Shared Book

Community

Collaborative Book

Company

Organisation Book

Create Book

Open Book file

Proposed Book management interface.

### 50\. Opening an encrypted Book

### Open encrypted Book

Archive-2026.vbook

Container format

Vimbai Book

Book identity

Encrypted until unlocked

Enter Book passphrase

Unlock Book

Use recovery key or authorised device

Illustrative interface, not a functioning decryption control.

### 51\. Book home-screen capabilities

```text
src/navigation/
├── mod.rs
├── descriptor.rs
├── capability_entries.rs
├── availability.rs
├── entitlement_context.rs
├── configuration.rs
└── validation.rs
```

Every Book shall expose only its applicable and authorised capabilities through its own home-screen context.

Book navigation definitions shall not independently implement UI rendering or commercial entitlement decisions.

### PART XII — EXISTING IMPLEMENTATION MIGRATION

### 52\. Offline-sync responsibility extraction

| Existing responsibility       | Proposed authoritative destination      |
| ----------------------------- | --------------------------------------- |
| Book identity and descriptor  | Books                                   |
| Book type registration        | Books                                   |
| Book configuration            | Books                                   |
| Book lifecycle                | Books                                   |
| Portable encrypted containers | Books                                   |
| Collections                   | Books                                   |
| Backup and restoration        | Books                                   |
| Organisation membership       | Tenancy                                 |
| Book access rule              | Tenancy                                 |
| Permission evaluation         | Existing access-control components      |
| Device synchronisation        | Offline-sync                            |
| Encrypted push/pull           | Offline-sync                            |
| Sync sequence and checkpoints | Offline-sync, exposed through contracts |
| Financial conflict validation | Authoritative financial components      |
| Cryptographic primitives      | Approved providers                      |

The existing Book record identifiers must be preserved during migration.

There must never be two authoritative Book registries operating independently.

### 53\. Compatibility infrastructure

```text
src/compatibility/
├── mod.rs
├── legacy_book.rs
├── legacy_tiers.rs
├── legacy_membership.rs
├── legacy_metadata.rs
├── legacy_sync.rs
├── legacy_key_envelopes.rs
├── record_mapping.rs
├── api_compatibility.rs
├── migration.rs
└── verification.rs
```

Existing Book consumers shall transition through compatibility interfaces until migration is complete.

The exact movement of source code from offline-sync must follow a complete inspection of its implementation, callers, dependency graph and tests.

### PART XIII — FORMAT SPECIFICATIONS

### 54\. Published specifications

```text
specifications/
├── vbook/
│   ├── README.md
│   ├── FORMAT.md
│   ├── BINARY_ENCODING.md
│   ├── ENVELOPE.md
│   ├── MANIFEST.md
│   ├── CRYPTOGRAPHIC_PROFILES.md
│   ├── KEY_ENVELOPES.md
│   ├── CHUNKING.md
│   ├── STREAMING.md
│   ├── INTEGRITY.md
│   ├── VERSIONING.md
│   └── TEST_VECTORS.md
├── vbooks/
│   ├── FORMAT.md
│   ├── COLLECTION_MANIFEST.md
│   ├── SELECTIVE_ACCESS.md
│   └── TEST_VECTORS.md
├── vbackup/
│   ├── FORMAT.md
│   ├── BACKUP_MANIFEST.md
│   ├── RESTORATION.md
│   └── TEST_VECTORS.md
├── vdelta/
│   ├── FORMAT.md
│   ├── BASE_REFERENCES.md
│   ├── CHANGE_ENCODING.md
│   └── TEST_VECTORS.md
├── vdoc/
│   ├── CONTAINER_PROFILE.md
│   └── DOCUMENT_CONTRACT.md
└── vtemplate/
    ├── CONTAINER_PROFILE.md
    └── TEMPLATE_CONTRACT.md
```

The binary format must be formally specified before production implementation, including exact field encoding, byte ordering, cryptographic context binding, length validation, version negotiation and canonicalisation.

The conceptual container structure in this design is not yet a frozen binary specification.

### PART XIV — TESTING AND VERIFICATION

### 55\. Testing architecture

```text
tests/
├── unit/
│   ├── book_invariants.rs
│   ├── type_registry.rs
│   ├── capability_resolution.rs
│   └── lifecycle.rs
├── integration/
│   ├── tenancy.rs
│   ├── identity.rs
│   ├── accounting.rs
│   ├── ledger.rs
│   ├── documents.rs
│   ├── offline_sync.rs
│   └── database.rs
├── formats/
│   ├── vbook.rs
│   ├── vbooks.rs
│   ├── vbackup.rs
│   ├── vdelta.rs
│   ├── vdoc.rs
│   └── vtemplate.rs
├── cryptography/
│   ├── test_vectors.rs
│   ├── authenticated_encryption.rs
│   ├── key_wrapping.rs
│   ├── key_rotation.rs
│   └── signature_verification.rs
├── security/
│   ├── tenant_isolation.rs
│   ├── unauthorized_export.rs
│   ├── ciphertext_tampering.rs
│   ├── truncation.rs
│   ├── downgrade.rs
│   ├── malicious_container.rs
│   └── metadata_leakage.rs
├── concurrency/
│   ├── simultaneous_creation.rs
│   ├── concurrent_snapshots.rs
│   ├── restoration_conflicts.rs
│   └── key_rotation_conflicts.rs
├── backup/
│   ├── full.rs
│   ├── incremental.rs
│   ├── differential.rs
│   └── collection.rs
├── restoration/
│   ├── complete_book.rs
│   ├── point_in_time.rs
│   ├── interrupted.rs
│   └── financial_integrity.rs
├── offline/
│   ├── creation.rs
│   ├── encrypted_export.rs
│   ├── removable_storage.rs
│   └── offline_restoration.rs
├── migration/
│   ├── legacy_books.rs
│   ├── legacy_membership.rs
│   ├── legacy_types.rs
│   └── compatibility.rs
├── conformance/
│   ├── canonical_encoding.rs
│   ├── cross_backend.rs
│   ├── cross_platform.rs
│   └── independent_reader.rs
├── fuzz/
│   ├── envelope_parser.rs
│   ├── manifest_parser.rs
│   └── container_reader.rs
└── scale/
    ├── large_books.rs
    ├── large_collections.rs
    ├── streaming.rs
    └── distributed_operations.rs
```

### 56\. Benchmarks

```text
benches/
├── book_creation.rs
├── capability_resolution.rs
├── snapshot_creation.rs
├── encryption.rs
├── decryption.rs
├── streaming_export.rs
├── streaming_import.rs
├── incremental_backup.rs
├── collection_access.rs
├── restoration.rs
└── verification.rs
```

Performance claims shall be supported by reproducible evidence rather than theoretical scalability alone.

### 57\. Documentation architecture

```text
docs/
├── README.md
├── ARCHITECTURE.md
├── RESPONSIBILITY_BOUNDARIES.md
├── BOOK_MODEL.md
├── BOOK_TYPES.md
├── CAPABILITY_MODEL.md
├── CONFIGURATION.md
├── LIFECYCLE.md
├── OWNERSHIP.md
├── TENANCY_INTEGRATION.md
├── DOCUMENT_INTEGRATION.md
├── LEDGER_INTEGRATION.md
├── CONTAINER_ARCHITECTURE.md
├── CRYPTOGRAPHIC_ARCHITECTURE.md
├── KEY_MANAGEMENT.md
├── THREAT_MODEL.md
├── COLLECTIONS.md
├── SNAPSHOTS.md
├── BACKUP.md
├── RESTORATION.md
├── PORTABILITY.md
├── OFFLINE_MODEL.md
├── SYNCHRONISATION.md
├── CONCURRENCY.md
├── RECOVERY.md
├── MIGRATION.md
├── COMPATIBILITY.md
├── PERFORMANCE.md
├── TESTING.md
├── IMPLEMENTATION_PLAN.md
├── READINESS.md
└── components/
    ├── foundation/
    ├── registry/
    ├── capabilities/
    ├── lifecycle/
    ├── container/
    ├── collections/
    ├── backup/
    ├── restoration/
    └── ...
```

Every implementation file must have an evidence-backed design contract defining its purpose, dependencies, public interfaces, invariants, security considerations, failure modes, resource behaviour, tests and acceptance criteria.

Exact documentation placement must be reconciled with repository-wide documentation requirements.

### PART XV — IMPLEMENTATION ROADMAP

### 58\. Dependency-first implementation

| Phase | Required deliverable                                  |
| ----- | ----------------------------------------------------- |
| 1     | Complete repository discovery                         |
| 2     | Approve Book responsibility extraction                |
| 3     | Establish compatibility tests for existing Books      |
| 4     | Introduce universal Book foundation                   |
| 5     | Introduce dynamic Book type registry                  |
| 6     | Integrate tenancy and access-control contracts        |
| 7     | Implement capability resolution                       |
| 8     | Implement Book configuration and lifecycle            |
| 9     | Establish component inventory and provisioning        |
| 10    | Implement consistent snapshots                        |
| 11    | Freeze encrypted container specification              |
| 12    | Implement reviewed cryptographic provider integration |
| 13    | Implement streaming container reader and writer       |
| 14    | Implement encrypted collections                       |
| 15    | Implement full and incremental backup                 |
| 16    | Implement restoration and reconciliation              |
| 17    | Integrate documents and all applicable domains        |
| 18    | Integrate offline synchronisation                     |
| 19    | Implement portability and migration                   |
| 20    | Integrate Book-specific application interfaces        |
| 21    | Perform security and cryptographic review             |
| 22    | Execute recovery, conformance and scale verification  |

### 59\. Production acceptance criteria

### Books production readiness

0/20

One authoritative Book registry

Existing Books migrate without data loss

Existing tenancy rules remain authoritative

New Book types can be registered without engine redesign

No duplicated ledger or accounting implementation

All applicable document types survive Book export and restoration

Encrypted Book formats have reviewed specifications

No universal Vimbai decryption key

Independent Book and collection access controls

Large containers support streaming

Malformed and modified containers are safely rejected

Backup completeness and restoration are independently verified

Older backups cannot silently overwrite newer records

Offline Book creation and recovery work

External storage receives no plaintext Book content

Cryptographic profiles support controlled evolution

Cross-platform and cross-backend conformance passes

Resource exhaustion and interrupted operations are recoverable

All applicable repository governance requirements are satisfied

Production claims are supported by reproducible evidence

This checklist describes future acceptance requirements, not completed implementation.

### PART XVI — FINAL ARCHITECTURAL DECISION

### 60\. Final repository placement

```text
rust/crates/
├── common/
├── kernel/
│   ├── ledger-core/
│   └── ledger-services/
├── domains/
├── calculations/
├── application/
├── adapters/
└── platform/
    ├── books/                 # Proposed universal Book crate
    │   ├── src/
    │   │   ├── registry/
    │   │   ├── types/
    │   │   ├── capabilities/
    │   │   ├── lifecycle/
    │   │   ├── container/
    │   │   ├── collections/
    │   │   ├── snapshots/
    │   │   ├── backup/
    │   │   ├── restoration/
    │   │   └── portability/
    │   ├── catalog/
    │   └── specifications/
    ├── documents/
    ├── identity/
    ├── tenancy/
    ├── access-control/
    ├── offline-sync/
    ├── events/
    ├── notifications/
    ├── integrations/
    ├── alerts/
    ├── webhooks/
    ├── admin/
    └── cache/
```

### 61\. Repository evidence and outstanding work

| Evidence                                          | Status           |
| ------------------------------------------------- | ---------------- |
| Current repository commit                         | Verified         |
| Rust workspace manifest                           | Fully read       |
| Proposed Books directory                          | Confirmed absent |
| Offline-sync directory inventory                  | Verified         |
| Offline-sync lib.rs                               | Fully read       |
| Offline-sync sync.rs                              | Partially read   |
| Tenancy lib.rs                                    | Fully read       |
| Tenancy access.rs                                 | Partially read   |
| Common lib.rs                                     | Partially read   |
| ADR-002                                           | Fully read       |
| ADR-003                                           | Partially read   |
| ADR-008                                           | Fully read       |
| ADR-010                                           | Partially read   |
| ADR-014                                           | Partially read   |
| ADR-015                                           | Partially read   |
| Root AGENTS.md                                    | Partially read   |
| Complete dependency reconciliation                | Pending          |
| Existing cryptographic implementation audit       | Pending          |
| Existing backup and recovery implementation audit | Pending          |
| Tests executed                                    | No               |
| Repository modified                               | No               |

The repository inspection establishes that Vimbai already has Book functionality within offline-sync and that tenancy owns important Book access rules.

The proposed directory structure, encrypted formats, cryptographic profiles and responsibility extraction are new architectural proposals. They must be reconciled against the remaining source files and architectural decisions before this specification can be certified D4.

### 62\. Long-term institutional vision

### Vimbai Books

Sovereign financial and institutional information

Universal Book engine

### One

Encrypted container family

### One

Book types

### Extensible

Book ownership

### Independent

Financial history

### Portable

Encryption keys

### Private

Vimbai Books should allow a person or institution to preserve its entire financial and documentary history in a secure, independently recoverable digital Book.

Users should be able to carry their Books anywhere, store them anywhere, recover them offline and migrate between environments without surrendering ownership of their information.

Vimbai owns the technology and format specification. Users own their Books, their information and their encryption keys.


## TRUST design upgrade: implementation handoff

All 31 explicitly named companion documents are covered. Open component-directory families require exact inventories. Preserve the existing 0/20 runtime acceptance state; Book profile, offline operation admission and durable effects require independent evidence.

See [repository adoption and verification](../../../../review/BATCH-118-REPOSITORY-ADOPTION.md). The existing design above is retained verbatim. These additions are proposed requirements, not runtime evidence or blanket supersession.

**Batch 093 implementation handoff reconciliation.** Separate effective profile revision for the same verified subject and new Company Book onboarding for a distinct subject. See [operation contracts](../../../../review/BATCH-093-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-093-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 091 implementation handoff reconciliation.** No automatic movement between Personal and Hustle Book history, data or authority. See [operation contracts](../../../../review/BATCH-091-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-091-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 087 implementation handoff reconciliation.** Restore data inert until current custody and separately authorized activation qualify. See [operation contracts](../../../../review/BATCH-087-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-087-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 085 implementation handoff reconciliation.** Use one approved Book storage and writer; no null-scope fallback or unauthenticated reopen. See [operation contracts](../../../../review/BATCH-085-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-085-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 082 implementation handoff reconciliation.** Household profile scopes a consented shared-cost register without changing general Book or ledger authorities. See [operation contracts](../../../../review/BATCH-082-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-082-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 080 implementation handoff reconciliation.** Attribute accrual receipts, service coverage, supplier and legacy mapping to same paying Book without rewriting archive. See [operation contracts](../../../../review/BATCH-080-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-080-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 079 implementation handoff reconciliation.** Scope employee reimbursement to the paying Book and qualified owner. See [operation contracts](../../../../review/BATCH-079-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-079-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 078 implementation handoff reconciliation.** Apply Book scope on every read, comparison or export; forecasting does not alter the ledger. See [operation contracts](../../../../review/BATCH-078-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-078-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 076 implementation handoff reconciliation.** Authorized projection never changes the original Book; full backups, subsets and target import are first-class separate modes. See [operation contracts](../../../../review/BATCH-076-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-076-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 074 implementation handoff reconciliation.** Use an explicit authorized lease profile and independent entity mapping; role or Book label does not enroll or pay a lease. See [operation contracts](../../../../review/BATCH-074-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-074-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 071 implementation handoff reconciliation.** Consignment remains an optional authorized Book capability; profile status or matching SKU is not owner authority or custody class. See [operation contracts](../../../../review/BATCH-071-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-071-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 068 implementation handoff reconciliation.** Scheduling is an explicit Book capability, not an implicit entitlement or permission inherited from a profile or member label. See [operation contracts](../../../../review/BATCH-068-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-068-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 067 implementation handoff reconciliation.** Enable deposit capability by policy without giving Vimbai custody or auto-collection authority; keep model consumer independent. See [operation contracts](../../../../review/BATCH-067-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-067-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 066 implementation handoff reconciliation.** Company Books keep separate entity identities and independent scopes; shared organization structure does not mirror journals. See [operation contracts](../../../../review/BATCH-066-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-066-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 065 implementation handoff reconciliation.** Community Books can enable restricted contributions independently of legal form; the feature records activity without custody or forced upgrade. See [operation contracts](../../../../review/BATCH-065-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-065-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 062 implementation handoff reconciliation.** Capture and expense authority remain consumer independent; prior enrolled offline Books use supported local capture only under an explicit capability. See [operation contracts](../../../../review/BATCH-062-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-062-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 061 implementation handoff reconciliation.** Book data scope and Accounting fiscal authority stay distinct; personal/Hustle day close and Community budget close do not lock the journal. See [operation contracts](../../../../review/BATCH-061-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-061-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 060 implementation handoff reconciliation.** Offer discovery is Book-profile scoped; Personal Basic excludes paid budgeting, analysis and managed cloud, while Hustle commercial terms remain unapproved. See [operation contracts](../../../../review/BATCH-060-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-060-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 058 implementation handoff reconciliation.** Payroll capability is explicit per authorized Book and employer scope; an enabled Book label does not grant payroll or access to employees. See [operation contracts](../../../../review/BATCH-058-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-058-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 057 implementation handoff reconciliation.** Distinguish functional, invoice, receipt and display currency; new receipt capability never coerces historic Books or documents. See [operation contracts](../../../../review/BATCH-057-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-057-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 056 implementation handoff reconciliation.** Expose the Community project pilot by explicit capability, not organizational label or legal classification; no automatic migration of existing Books. See [operation contracts](../../../../review/BATCH-056-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-056-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 055 implementation handoff reconciliation.** Keep chargeback review within the Book and authorized merchant scope. Do not infer ownership, cross-Book setoff or send outreach from a review action. See [operation contracts](../../../../review/BATCH-055-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-055-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 054 implementation handoff reconciliation.** Keep Book sale, drawer cash, mobile provider capture, batch settlement, bank match and posting separate. See [operation contracts](../../../../review/BATCH-054-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-054-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 053 implementation handoff reconciliation.** Same-Book supplier advancement does not imply supplier contact, cash custody or debt before owner qualification. Currency, tenant and ownership boundaries survive the entire sequence. See [operation contracts](../../../../review/BATCH-053-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-053-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 052 implementation handoff reconciliation.** Distinguish order terms, hold, pick, issue, delivery, invoice, observed payment and posted journal. Order acceptance does not reserve stock. See [operation contracts](../../../../review/BATCH-052-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-052-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 051 implementation handoff reconciliation.** This same-Book transfer profile cannot settle inter-entity movements or change ownership. Keep draft, reservation, custody, receipt and inspection statuses independent. See [operation contracts](../../../../review/BATCH-051-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-051-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 050 implementation handoff reconciliation.** Stock count, custody, valuation and journal states must be independently shown per Book and site. A count alone has no stock or financial mutation. See [operation contracts](../../../../review/BATCH-050-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-050-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 049 implementation handoff reconciliation.** Purchasing views share existing owners. Order, delivery, acceptance, invoice, AP and payment statuses cannot imply one another. See [operation contracts](../../../../review/BATCH-049-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-049-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 048 implementation handoff reconciliation.** Hustle return profiles orchestrate existing owners; local drafts have no remote stock, credit, payment or posting effects. See [operation contracts](../../../../review/BATCH-048-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-048-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 047 implementation handoff reconciliation.** Personal, Household, Hustle, Community, Sole Trader and Company share the portable format without conflating audience, obligations or ownership. Profile transition or connection to another legal entity is not a same-Book restore. See [operation contracts](../../../../review/BATCH-047-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-047-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 046 implementation handoff reconciliation.** Month review reads a pre-enrolled Book and never creates a Book. Keep statement, Book, reconciliation and Ledger statuses distinct; support only qualified native-currency projections. See [operation contracts](../../../../review/BATCH-046-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-046-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 045 implementation handoff reconciliation.** Report day/shift summaries against explicit scoped cuts. Enrolled local capability can keep pending review offline, but receipt and authorized current ownership are essential before finalization. This is not remote Book creation. See [operation contracts](../../../../review/BATCH-045-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-045-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 044 implementation handoff reconciliation.** First Hustle profile assumes an already admitted Book and device; sale capture offline is distinct from offline Book creation. Maintain Book identity, scope, profile and qualified proof as separate requirements. See [operation contracts](../../../../review/BATCH-044-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-044-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 043 compatibility and cutover reconciliation.** Keep Book identity, profile, security scope, original operation references and historical data independent through move, export, restore or profile change. A profile migration is not a new legal entity or new Book writer by implication; only qualified profile-specific proofs enable write. [Implementation gates](../../../../review/BATCH-043-IMPLEMENTATION-GATES.md) · [Synthetic verification contracts](../../../../review/BATCH-043-ACCEPTANCE-INDEX.md). The existing text remains intact. No runtime check was run.

**Batch 107 reconciliation.** Use explicit source and membership evidence for selection, invitations, creation and organizational placement; legacy fallback is presentation only. See [depth review](../../../../review/BATCH-107-MOBILE-IMPLEMENTATION-PACKET.md).
