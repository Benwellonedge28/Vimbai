**Status:** design specification. It is not evidence that anything described here is implemented.

### VIMBAI — COMPREHENSIVE TENANCY DESIGN

Target file: `rust/crates/platform/tenancy/TENANCY-DESIGN.md` Package: `vimbai_tenancy` Architectural layer: Platform Target design readiness: D4 Implementation strategy: Expand and strengthen the existing crate without introducing a competing tenancy engine.

The design shall establish tenancy as Vimbai's authoritative organisational, membership and institutional isolation boundary, supporting independent Books, multinational organisations, communities, governments, self-hosted deployments and federated infrastructure.

It shall preserve the existing crate's identity, integrate with the other components we have discussed, and avoid duplicating `ledger-core`, security, identity, access-control, administration, Books or other authoritative components.

### 1\. Repository baseline and evidence

The current repository commit is:

```text
7135be423415fa85b87ce029d99bbc6669ba416f
```

[View the actual tenancy crate at this commit](https://github.com/Benwellonedge28/Vimbai/tree/7135be423415fa85b87ce029d99bbc6669ba416f/rust/crates/platform/tenancy)

The commit matches the one inspected in the preceding assessment, during which all three Rust source files and the manifest were read completely. The manifest and crate entry point have also been rechecked.

### 1.1 Existing structure

```text
rust/crates/platform/tenancy/
├── Cargo.toml
└── src/
    ├── access.rs
    ├── lib.rs
    └── organisation.rs
```

### 1.2 Existing dependencies

```toml
[dependencies]
vimbai_common = { path = "../../common" }
vimbai_store = { path = "../../adapters/database" }
vimbai_service_offline_sync = { path = "../offline-sync" }
serde_json = { workspace = true }
chrono = { version = "0.4", default-features = false, features = ["std", "clock"] }
```

### 1.3 Existing implementation

The crate currently provides organisation creation, membership management, Book association, administrative membership checks and central Book access resolution.

The existing persistent record kinds are:

```text
Organization
OrganizationMembership
```

These identifiers must remain compatible with existing stored records unless an explicitly approved migration changes them.

### 1.4 Evidence limitations

The locally implemented `domains/security/SECURITY_CONTRACT.md` is still absent from the inspected GitHub commit. Its functionality shall be reused, as previously directed, but its exact interfaces cannot yet be verified against GitHub.

The following design is therefore a proposed implementation specification, not a claim that the expanded modules already exist.

### 2\. Purpose

The tenancy crate shall establish:

* Authoritative organisational boundaries.

* Organisation and membership lifecycle management.

* Institutional ownership and stewardship relationships.

* Book-to-organisation associations.

* Tenant context resolution.

* Cross-tenant isolation requirements.

* Organisational hierarchies and operational relationships.

* Membership eligibility and revocation.

* Sovereign and federated organisational participation.

* Offline tenant context and reconciliation.

* Tenant-aware portability and restoration.

* Protection against unauthorised ownership changes.

Tenancy shall operate independently of financial accounting semantics.

An organisation must be able to exist before creating any Book. A person must also be able to maintain independent Books without creating an organisation.

### 3\. Architectural ownership

| Component                    | Authoritative responsibility                                        |
| ---------------------------- | ------------------------------------------------------------------- |
| platform/tenancy             | Tenant boundaries, organisational memberships and Book associations |
| platform/books               | Proposed Book engine, types, lifecycle and encrypted containers     |
| platform/identity            | Authentication, accounts, credentials and authenticated principals  |
| domains/identity             | Legal, financial and economic identity                              |
| platform/access-control/rbac | Roles, permissions and assignments                                  |
| platform/access-control/abac | Attribute-based authorisation                                       |
| domains/security             | Security policies, obligations, enforcement and protection          |
| platform/admin               | Administrative operations and configuration                         |
| platform/documents           | Document management and lifecycle                                   |
| platform/offline-sync        | Replication, transport and synchronisation                          |
| platform/events              | Event publication and delivery                                      |
| platform/notifications       | Notification delivery                                               |
| platform/cache               | Caching infrastructure                                              |
| domains/equity               | Financial ownership and equity interests                            |
| domains/accounting           | Accounting principles and semantics                                 |
| domains/compliance           | Regulatory obligations                                              |
| domains/audit                | Audit assessment and assurance                                      |
| kernel/ledger-core           | Authoritative financial recording                                   |
| kernel/ledger-services       | Ledger read and service operations                                  |
| adapters/database            | Database persistence and transactional mechanisms                   |
| application                  | Cross-component orchestration                                       |
| common                       | Shared foundational primitives                                      |

Tenancy must never introduce a second financial ledger, authentication engine, permission engine, encryption engine, database engine or synchronisation engine.

### 4\. Universal tenant architecture

Sovereign Vimbai deployment

Offline, self-hosted, cloud or federated

Tenancy boundary

Organisations · Memberships · Ownership · Isolation

Organisation A

Independent institutional boundary

Company Book

Project Book

Community Book

Organisation B

Independent institutional boundary

Government Book

Fund Book

Operations Book

Independent Books

Personal Book

Household Book

Illustrative Book arrangements. Book types are defined by the Books component, not tenancy.

The architecture shall accommodate individuals, families, communities, companies, partnerships, cooperatives, charities, foundations, trusts, financial institutions, governments and international organisations.

Adding a new organisational form must not require rewriting the tenancy engine.

### 5\. Complete proposed directory structure

```text
rust/crates/platform/tenancy/
│
├── AGENTS.md
├── Cargo.toml
├── README.md
├── TENANCY-DESIGN.md
├── TENANCY-CONTRACT.md
├── CHANGELOG.md
│
├── src/
│   ├── lib.rs
│   ├── access.rs
│   ├── organisation.rs
│   │
│   ├── foundation/
│   ├── contracts/
│   ├── tenants/
│   ├── organisations/
│   ├── organisation_types/
│   ├── organisational_units/
│   ├── relationships/
│   ├── membership/
│   ├── invitations/
│   ├── ownership/
│   ├── succession/
│   ├── book_associations/
│   ├── tenant_context/
│   ├── boundaries/
│   ├── isolation/
│   ├── access_resolution/
│   ├── tenant_discovery/
│   ├── lifecycle/
│   ├── provisioning/
│   ├── federation/
│   ├── collaboration/
│   ├── configuration/
│   ├── persistence/
│   ├── concurrency/
│   ├── offline_tenancy/
│   ├── synchronisation/
│   ├── portability/
│   ├── recovery/
│   ├── retention/
│   ├── events/
│   ├── integration/
│   ├── migration/
│   ├── compatibility/
│   ├── resources/
│   ├── diagnostics/
│   └── errors/
│
├── catalog/
│   ├── organisation_types/
│   ├── relationship_types/
│   ├── membership_profiles/
│   ├── lifecycle_profiles/
│   └── migrations/
│
├── contracts/
│   ├── schemas/
│   ├── state_machines/
│   ├── requirements/
│   └── compatibility/
│
├── specifications/
├── docs/
├── tests/
├── benches/
├── fixtures/
└── examples/
```

This is the target logical decomposition. A file shall only be introduced where it has a distinct implementation responsibility. Empty modules, speculative wrappers and duplicated contracts are prohibited.

### 6\. Existing source expansion

### 6.1 `lib.rs`

The crate entry point shall retain:

```rust
#![forbid(unsafe_code)]
```

It shall define the supported public interfaces, expose approved tenancy modules and preserve compatible existing exports.

Internal persistence representations and unchecked mutation operations must not become unrestricted public interfaces.

### 6.2 `organisation.rs`

The existing file shall progressively become the compatibility interface for:

```text
create
get
mine
members
grant
membership_for
active_membership
require_administrator
add_member
books_of
attach_book
slug_of
```

The underlying implementations shall move into their authoritative modules.

The existing `detach_book()` operation shall be retired following the previously agreed ADR-010 direction, subject to current ADR and consumer reconciliation.

### 6.3 `access.rs`

This file shall remain the central compatibility interface for:

```text
allows
require
membership_check
organisation_of
Access
Via
```

The legacy `may_write()` and `may_configure()` methods shall not be treated as sufficient authorisation for protected operations.

They must be reconciled with RBAC, ABAC and security.

### 7\. Foundation

```text
src/foundation/
├── mod.rs
├── tenant_reference.rs
├── organisation_reference.rs
├── membership_reference.rs
├── principal_reference.rs
├── book_reference.rs
├── relationship_reference.rs
├── namespace_reference.rs
├── revision.rs
├── validity.rs
├── invariants.rs
└── validation.rs
```

Responsibilities:

| File                      | Purpose                                            |
| ------------------------- | -------------------------------------------------- |
| tenant_reference.rs       | Typed tenant references                            |
| organisation_reference.rs | Stable organisation identity references            |
| membership_reference.rs   | Membership identity references                     |
| principal_reference.rs    | References to authoritative authenticated subjects |
| book_reference.rs         | References to authoritative Books                  |
| relationship_reference.rs | Organisational relationship references             |
| namespace_reference.rs    | Deployment and federation namespaces               |
| revision.rs               | Tenancy-specific revision semantics                |
| validity.rs               | Membership and relationship validity               |
| invariants.rs             | Fundamental tenancy invariants                     |
| validation.rs             | Shared tenancy-specific validation                 |

Shared identifier generation, time representation, serialisation primitives and cryptographic functions shall reuse existing authoritative components.

### 8\. Internal contracts

```text
src/contracts/
├── mod.rs
├── tenant_contract.rs
├── organisation_contract.rs
├── membership_contract.rs
├── ownership_contract.rs
├── boundary_contract.rs
├── isolation_contract.rs
├── association_contract.rs
├── lifecycle_contract.rs
├── federation_contract.rs
├── persistence_contract.rs
└── compatibility_contract.rs
```

These modules shall define typed interfaces, operation requirements, outcomes and component obligations.

They shall not duplicate repository-wide published wire contracts.

### 9\. Tenant model

```text
src/tenants/
├── mod.rs
├── tenant.rs
├── tenant_descriptor.rs
├── tenant_reference.rs
├── tenant_registry.rs
├── tenant_namespace.rs
├── tenant_status.rs
├── tenant_revision.rs
├── tenant_resolution.rs
├── tenant_validation.rs
└── tenant_projection.rs
```

The tenant abstraction shall represent an authoritative organisational boundary or an applicable independent Book boundary.

It must not create a second organisation record.

### 9.1 Tenant descriptor

The logical descriptor shall contain applicable references to:

```text
Tenant identity
Boundary kind
Deployment namespace
Organisation identity
Independent Book identity
Lifecycle status
Current revision
Authority reference
Validity information
Configuration reference
```

Only fields applicable to the boundary kind shall be populated.

### 9.2 Fundamental rules

A tenant shall not be identified by its display name, email address, slug or physical database location.

Renaming an organisation must not change its identity or ownership of Books.

### 10\. Organisation management

```text
src/organisations/
├── mod.rs
├── organisation_record.rs
├── organisation_descriptor.rs
├── organisation_registry.rs
├── organisation_profile.rs
├── organisation_name.rs
├── organisation_slug.rs
├── organisation_namespace.rs
├── organisation_status.rs
├── organisation_revision.rs
│
├── registration/
│   ├── mod.rs
│   ├── registration_request.rs
│   ├── registration_validation.rs
│   ├── registration_plan.rs
│   ├── initial_ownership.rs
│   └── registration_result.rs
│
├── queries/
│   ├── mod.rs
│   ├── organisation_lookup.rs
│   ├── organisation_listing.rs
│   ├── organisation_projection.rs
│   └── organisation_statistics.rs
│
└── updates/
    ├── mod.rs
    ├── profile_update.rs
    ├── name_update.rs
    ├── slug_update.rs
    ├── status_update.rs
    └── revision_validation.rs
```

### 10.1 Organisation creation

Organisation creation and initial ownership establishment must be atomic.

An interrupted operation must not leave an active organisation without an owner.

### 10.2 Organisation naming

Multiple organisations may share the same display name.

Slugs shall be allocated using authoritative uniqueness constraints rather than scanning a limited list of existing organisations.

The existing fixed 2,000-record lookup and suffix range shall be removed.

### 10.3 Organisation statistics

Tenancy may calculate organisational metadata such as membership and Book counts.

Financial statistics, financial performance, account balances and consolidated statements remain outside tenancy.

### 11\. Organisation types

```text
src/organisation_types/
├── mod.rs
├── organisation_type.rs
├── type_descriptor.rs
├── type_registry.rs
├── type_schema.rs
├── type_resolution.rs
├── type_validation.rs
├── type_revision.rs
└── compatibility.rs
```

Organisation types shall be declarative, versioned and extensible where consistent with repository governance.

They may describe institutional arrangements without embedding industry-specific business logic.

Legal registration, legal forms and verification remain with domain identity.

### 12\. Organisational units

```text
src/organisational_units/
├── mod.rs
├── unit_reference.rs
├── unit_descriptor.rs
├── unit_registry.rs
├── unit_type.rs
├── unit_relationship.rs
├── unit_membership.rs
├── unit_status.rs
│
├── hierarchy/
│   ├── mod.rs
│   ├── parent_unit.rs
│   ├── child_unit.rs
│   ├── hierarchy_resolution.rs
│   ├── hierarchy_traversal.rs
│   ├── hierarchy_validation.rs
│   └── cycle_detection.rs
│
└── lifecycle/
    ├── mod.rs
    ├── unit_creation.rs
    ├── unit_reorganisation.rs
    ├── unit_restriction.rs
    └── unit_retirement.rs
```

Organisational units may represent branches, departments, divisions, offices, committees, operational groups and administrative regions.

An organisational unit shall not automatically become a separate tenant.

A legally and operationally independent subsidiary should generally have its own organisation boundary.

Parent organisations, independent subsidiaries and internal operational units.

Hierarchy traversal must detect cycles and respect configurable resource budgets.

### 13\. Organisational relationships

```text
src/relationships/
├── mod.rs
├── relationship.rs
├── relationship_type.rs
├── relationship_registry.rs
├── relationship_scope.rs
├── relationship_validity.rs
├── relationship_revision.rs
├── relationship_status.rs
├── relationship_validation.rs
│
├── hierarchy/
│   ├── mod.rs
│   ├── parent_reference.rs
│   ├── child_reference.rs
│   ├── hierarchy_resolution.rs
│   └── cycle_validation.rs
│
└── external/
    ├── mod.rs
    ├── external_organisation_reference.rs
    ├── affiliation_reference.rs
    ├── collaboration_reference.rs
    └── federation_reference.rs
```

Relationship types may represent operational affiliation, institutional association, administrative hierarchy and authorised collaboration.

Tenancy shall not calculate:

* Equity ownership percentages.

* Beneficial ownership.

* Financial control under accounting standards.

* Consolidation adjustments.

* Intercompany balances.

Those responsibilities belong to their authoritative domains.

### 14\. Membership infrastructure

```text
src/membership/
├── mod.rs
├── membership.rs
├── membership_id.rs
├── membership_registry.rs
├── membership_scope.rs
├── membership_status.rs
├── membership_revision.rs
├── membership_validity.rs
├── membership_role_reference.rs
│
├── lifecycle/
│   ├── mod.rs
│   ├── pending.rs
│   ├── activation.rs
│   ├── suspension.rs
│   ├── reactivation.rs
│   ├── expiration.rs
│   ├── withdrawal.rs
│   └── revocation.rs
│
├── operations/
│   ├── mod.rs
│   ├── grant.rs
│   ├── update.rs
│   ├── suspend.rs
│   ├── revoke.rs
│   └── reinstate.rs
│
├── queries/
│   ├── mod.rs
│   ├── membership_lookup.rs
│   ├── active_membership.rs
│   ├── organisation_members.rs
│   ├── principal_memberships.rs
│   └── membership_history.rs
│
└── validation/
    ├── mod.rs
    ├── principal_validation.rs
    ├── organisation_validation.rs
    ├── uniqueness_validation.rs
    ├── lifecycle_validation.rs
    └── authority_binding.rs
```

### 14.1 Membership model

Each membership shall maintain an authoritative relationship between a principal and an organisation.

A membership may contain:

```text
Membership identifier
Organisation reference
Principal reference
Membership status
Role-assignment reference
Effective time
Expiration time
Creation evidence reference
Current revision
Revocation evidence reference
```

Role definitions and permission assignments must not be independently recreated in tenancy.

### 14.2 Membership lifecycle

Suspension may permit authorised reactivation. Revocation and expiration preserve historical evidence.

A revoked membership must not silently become active through an ordinary profile update.

### 15\. Invitations

```text
src/invitations/
├── mod.rs
├── invitation.rs
├── invitation_reference.rs
├── invitation_registry.rs
├── invitation_scope.rs
├── invitation_status.rs
├── invitation_validity.rs
│
├── issuance/
│   ├── mod.rs
│   ├── invitation_request.rs
│   ├── recipient_binding.rs
│   ├── issuance_validation.rs
│   └── invitation_creation.rs
│
├── acceptance/
│   ├── mod.rs
│   ├── acceptance_request.rs
│   ├── recipient_verification.rs
│   ├── acceptance_validation.rs
│   └── membership_activation.rs
│
└── termination/
    ├── mod.rs
    ├── invitation_rejection.rs
    ├── invitation_cancellation.rs
    └── invitation_expiration.rs
```

Invitations shall be recipient-bound, scope-bound, revocable and protected against unauthorised reuse.

Invitation delivery belongs to notifications and integrations.

Cryptographic invitation protection and Book-key distribution must reuse security and Book infrastructure.

Existing offline-sync invitations must be reconciled before introducing these modules.

### 16\. Platform ownership

```text
src/ownership/
├── mod.rs
├── ownership_reference.rs
├── ownership_relationship.rs
├── ownership_registry.rs
├── ownership_revision.rs
├── ownership_validation.rs
│
├── establishment/
│   ├── mod.rs
│   ├── initial_ownership.rs
│   └── ownership_grant.rs
│
├── transfer/
│   ├── mod.rs
│   ├── transfer_request.rs
│   ├── transfer_validation.rs
│   ├── transfer_plan.rs
│   ├── approval_binding.rs
│   └── transfer_execution.rs
│
└── protection/
    ├── mod.rs
    ├── last_owner_protection.rs
    ├── ownership_removal.rs
    ├── concurrent_ownership_validation.rs
    └── ownership_escalation_validation.rs
```

Platform ownership represents institutional stewardship authority.

It is not proof of ownership of company shares, property, cash, investments or other assets.

The last-owner invariant must be enforced atomically across concurrent operations.

### 17\. Succession

```text
src/succession/
├── mod.rs
├── succession_reference.rs
├── succession_request.rs
├── successor_reference.rs
├── succession_status.rs
├── succession_validation.rs
├── evidence_binding.rs
├── approval_binding.rs
├── succession_plan.rs
├── succession_execution.rs
└── succession_history.rs
```

Succession shall support authorised institutional continuity following changes in stewardship, retirement, incapacity, death or organisational restructuring.

Legal evidence shall come from domain identity, documents and applicable compliance components.

Approval and recovery security requirements must come from the existing security implementation.

### 18\. Book associations

```text
src/book_associations/
├── mod.rs
├── book_association.rs
├── association_reference.rs
├── association_registry.rs
├── organisation_of_book.rs
├── books_of_organisation.rs
├── association_validation.rs
├── association_revision.rs
│
├── attachment/
│   ├── mod.rs
│   ├── attachment_request.rs
│   ├── source_ownership_validation.rs
│   ├── destination_validation.rs
│   ├── existing_association_validation.rs
│   ├── attachment_plan.rs
│   ├── attachment_execution.rs
│   └── attachment_verification.rs
│
└── compatibility/
    ├── mod.rs
    ├── legacy_association.rs
    ├── legacy_membership.rs
    └── retired_detachment.rs
```

### 18.1 Association invariants

A Book may belong to exactly one organisation or remain independent.

Attaching a Book requires authoritative source ownership, destination authority and applicable security approval.

A Book already attached to another organisation must not be silently reassigned.

Ordinary detachment shall be retired under the agreed architectural direction.

### 18.2 Authoritative Book ownership

Tenancy owns the institutional association.

Books owns the Book definition, Book lifecycle and encrypted container.

The same association must not be independently writable in both components.

### 19\. Tenant context

```text
src/tenant_context/
├── mod.rs
├── tenant_context.rs
├── context_reference.rs
├── context_resolution.rs
├── context_validation.rs
├── principal_binding.rs
├── organisation_binding.rs
├── membership_binding.rs
├── book_binding.rs
├── context_revision.rs
├── context_freshness.rs
└── context_projection.rs
```

A resolved tenant context shall identify the authoritative principal, applicable tenant, organisation, Book, membership and relevant revision.

It shall carry references to authentication and security evidence rather than recreate those systems.

Client-supplied identifiers are requests for context resolution, not evidence of authority.

### 20\. Tenant boundaries

```text
src/boundaries/
├── mod.rs
├── tenant_boundary.rs
├── organisation_boundary.rs
├── independent_book_boundary.rs
├── resource_boundary.rs
├── boundary_resolution.rs
├── boundary_validation.rs
├── boundary_transition.rs
└── cross_boundary_reference.rs
```

Every protected resource must resolve to its applicable boundary.

Cross-boundary references must not imply cross-boundary access.

### 21\. Tenant isolation

```text
src/isolation/
├── mod.rs
├── isolation_requirements.rs
│
├── data/
│   ├── mod.rs
│   ├── resource_scope_validation.rs
│   ├── query_scope_validation.rs
│   ├── write_scope_validation.rs
│   └── relationship_scope_validation.rs
│
├── infrastructure/
│   ├── mod.rs
│   ├── storage_scope_requirements.rs
│   ├── cache_scope_requirements.rs
│   ├── search_scope_requirements.rs
│   ├── event_scope_requirements.rs
│   └── background_job_scope.rs
│
└── verification/
    ├── mod.rs
    ├── cross_tenant_validation.rs
    ├── boundary_consistency.rs
    └── isolation_verification.rs
```

Tenancy shall define isolation requirements, while the relevant infrastructure implements the mechanisms.

| Resource                | Required boundary                             |
| ----------------------- | --------------------------------------------- |
| Financial transactions  | Book                                          |
| Ledger records          | Book                                          |
| Organisation membership | Organisation                                  |
| Documents               | Applicable document and Book scope            |
| Administrative settings | Applicable administrative scope               |
| Search results          | Authorised tenant scope                       |
| Cache entries           | Tenant-aware namespace                        |
| Background jobs         | Authoritative execution context               |
| Events                  | Authorised publication and subscription scope |
| Backups                 | Applicable encrypted tenant or Book scope     |
| Audit evidence          | Applicable protected scope                    |

Failure of one organisation must not unnecessarily interrupt unrelated organisations.

Physical isolation, database partitioning and infrastructure resource allocation remain responsibilities of the relevant deployment and database infrastructure.

### 22\. Access resolution

```text
src/access_resolution/
├── mod.rs
├── membership_eligibility.rs
├── access_context.rs
├── access_resolution.rs
├── access_refusal.rs
│
├── routes/
│   ├── mod.rs
│   ├── organisation_membership_route.rs
│   └── independent_book_membership_route.rs
│
├── evidence/
│   ├── mod.rs
│   ├── membership_evidence.rs
│   ├── membership_freshness.rs
│   └── evidence_projection.rs
│
└── integration/
    ├── mod.rs
    ├── permission_binding.rs
    └── security_binding.rs
```

### 22.1 Authoritative access pipeline

### 1

Platform identity

Authenticate the principal

### 2

Tenancy

Resolve the applicable institutional boundary

### 3

Access-control

Evaluate operation permissions

### 4

Security

Evaluate protective policies and obligations

### 5

Application

Coordinate authorised execution

### 6

Domain or kernel

Execute within authoritative invariants

This represents logical enforcement stages, not necessarily separate network calls.

### 22.2 Mandatory correction

The current `allows()` implementation falls back to direct Book membership for organisation-owned Books.

The corrected rule shall distinguish the two cases:

| Book ownership          | Membership requirement                 |
| ----------------------- | -------------------------------------- |
| Organisation-owned      | Active membership in that organisation |
| Independent             | Active direct Book membership          |
| Unknown or inconsistent | Refuse or return indeterminate         |

There shall be no unauthorised third access route.

Membership eligibility shall never override a security refusal, missing permission or ledger invariant.

### 23\. Tenant discovery

```text
src/tenant_discovery/
├── mod.rs
├── authorised_organisations.rs
├── authorised_books.rs
├── membership_projection.rs
├── organisation_search.rs
├── tenant_selection.rs
├── tenant_listing.rs
├── pagination.rs
└── visibility_validation.rs
```

A principal shall be able to participate in multiple independent organisations.

Discovery shall expose only authorised information.

Unauthorised tenant existence must not be disclosed through search results, error responses, statistics or suggestions.

### 24\. Tenant lifecycle

```text
src/lifecycle/
├── mod.rs
├── tenant_state.rs
├── lifecycle_transition.rs
├── lifecycle_validation.rs
│
├── transitions/
│   ├── mod.rs
│   ├── provisioning.rs
│   ├── activation.rs
│   ├── restriction.rs
│   ├── suspension.rs
│   ├── reactivation.rs
│   ├── closure.rs
│   ├── archival.rs
│   └── retirement.rs
│
└── history/
    ├── mod.rs
    ├── lifecycle_revision.rs
    ├── transition_history.rs
    └── transition_evidence_binding.rs
```

Organisation lifecycle shall remain independent of accounting periods.

Closing an organisation does not mean closing an accounting month or deleting its financial records.

### 25\. Provisioning

```text
src/provisioning/
├── mod.rs
├── provisioning_request.rs
├── provisioning_plan.rs
├── provisioning_validation.rs
├── initial_membership.rs
├── initial_configuration_binding.rs
├── book_provisioning_binding.rs
├── provisioning_checkpoint.rs
├── provisioning_verification.rs
└── provisioning_recovery.rs
```

Provisioning shall establish an organisation and its initial valid ownership.

Where Book creation, security configuration or other cross-component operations are required, application shall orchestrate them.

Incomplete provisioning must remain distinguishable from successful activation.

### 26\. Federation

```text
src/federation/
├── mod.rs
├── federation_reference.rs
├── external_tenant_reference.rs
├── federation_relationship.rs
├── federation_registry.rs
├── namespace_resolution.rs
├── federation_status.rs
│
├── participation/
│   ├── mod.rs
│   ├── external_membership_reference.rs
│   ├── participant_resolution.rs
│   └── participation_validation.rs
│
├── bindings/
│   ├── mod.rs
│   ├── trust_binding.rs
│   ├── identity_binding.rs
│   └── security_binding.rs
│
└── lifecycle/
    ├── mod.rs
    ├── federation_establishment.rs
    ├── federation_restriction.rs
    ├── federation_revocation.rs
    └── federation_termination.rs
```

Federation shall permit independent Vimbai deployments to cooperate without surrendering sovereignty.

External identifiers must be namespace-qualified.

Tenancy shall not implement federation transport protocols, authentication protocols or cryptographic trust engines.

### 27\. Cross-tenant collaboration

```text
src/collaboration/
├── mod.rs
├── collaboration_reference.rs
├── collaboration_relationship.rs
├── participant_reference.rs
├── collaboration_scope.rs
├── collaboration_validity.rs
├── collaboration_status.rs
├── collaboration_validation.rs
├── disclosure_binding.rs
└── termination.rs
```

Independent organisations may collaborate on projects, commercial relationships, audits, community activities and institutional programmes.

Collaboration shall not merge their Books or confer unrestricted access to their resources.

Any shared resource must remain subject to explicit authorisation and applicable security requirements.

### 28\. Configuration

```text
src/configuration/
├── mod.rs
├── tenant_configuration.rs
├── organisation_settings.rs
├── configuration_schema.rs
├── configuration_revision.rs
├── configuration_validation.rs
├── configuration_projection.rs
└── admin_binding.rs
```

Tenancy owns configuration affecting tenant semantics.

It must not absorb financial policies, subscription policies, system administration, security policies or Book configuration.

### 29\. Persistence contracts

```text
src/persistence/
├── mod.rs
├── organisation_repository_contract.rs
├── membership_repository_contract.rs
├── association_repository_contract.rs
├── relationship_repository_contract.rs
├── invitation_repository_contract.rs
├── uniqueness_requirements.rs
├── indexing_requirements.rs
├── transaction_requirements.rs
├── pagination_requirements.rs
└── consistency_requirements.rs
```

The database adapter shall implement persistence mechanisms.

Tenancy shall specify requirements for uniqueness, transactional consistency, indexed access, revision checking and isolation.

It shall not implement SQLite, PostgreSQL or another database backend.

### 30\. Concurrency

```text
src/concurrency/
├── mod.rs
├── expected_revision.rs
├── membership_revision_conflict.rs
├── ownership_conflict.rs
├── organisation_revision_conflict.rs
├── association_conflict.rs
├── relationship_conflict.rs
├── idempotency_binding.rs
├── transaction_binding.rs
└── reconciliation.rs
```

Concurrent operations must preserve all tenancy invariants.

Particular attention is required for:

| Concurrent operation   | Required guarantee                         |
| ---------------------- | ------------------------------------------ |
| Organisation creation  | No duplicate identity or partial ownership |
| Membership grant       | No conflicting duplicate membership        |
| Membership revocation  | No unauthorised resurrection               |
| Ownership demotion     | Last valid owner preserved                 |
| Book attachment        | At most one organisation association       |
| Slug allocation        | Authoritative uniqueness                   |
| Tenant suspension      | Consistent operation eligibility           |
| Offline reconciliation | No silent authority escalation             |

### 31\. Offline tenancy

```text
src/offline_tenancy/
├── mod.rs
├── offline_tenant_context.rs
├── local_organisation.rs
├── local_membership.rs
├── cached_membership_evidence.rs
├── membership_freshness.rs
├── offline_authority_binding.rs
│
├── operations/
│   ├── mod.rs
│   ├── local_membership_resolution.rs
│   ├── deferred_membership_change.rs
│   └── offline_operation_validation.rs
│
└── reconciliation/
    ├── mod.rs
    ├── offline_conflict.rs
    ├── membership_reconciliation.rs
    ├── ownership_reconciliation.rs
    └── boundary_reconciliation.rs
```

Vimbai shall remain useful without internet access.

Offline operation eligibility shall depend on authoritative local evidence and applicable security policy.

A disconnected device cannot immediately learn about a revocation occurring elsewhere. The system must represent this limitation explicitly rather than claim real-time revocation guarantees.

### 32\. Synchronisation integration

```text
src/synchronisation/
├── mod.rs
├── organisation_change.rs
├── membership_change.rs
├── ownership_change.rs
├── association_change.rs
├── relationship_change.rs
├── conflict_requirements.rs
├── replication_binding.rs
└── reconciliation.rs
```

Tenancy owns the semantics of organisational changes.

Offline-sync owns replication, transport, checkpoints and synchronisation execution.

Last-write-wins shall not silently resolve security-sensitive ownership, membership or boundary conflicts.

### 33\. Portability

```text
src/portability/
├── mod.rs
├── tenant_export_descriptor.rs
├── organisation_snapshot_reference.rs
├── membership_snapshot_reference.rs
├── relationship_snapshot_reference.rs
├── book_collection_binding.rs
│
├── export/
│   ├── mod.rs
│   ├── export_scope.rs
│   ├── export_validation.rs
│   └── export_projection.rs
│
├── import/
│   ├── mod.rs
│   ├── import_scope.rs
│   ├── import_validation.rs
│   ├── namespace_reconciliation.rs
│   └── identity_reconciliation.rs
│
└── restoration/
    ├── mod.rs
    ├── restoration_binding.rs
    ├── ownership_validation.rs
    └── association_validation.rs
```

### 33.1 Encrypted Book formats

Tenancy shall integrate with the previously proposed Vimbai encrypted formats.

| Format     | Tenancy integration                                        |
| ---------- | ---------------------------------------------------------- |
| .vbook     | Validate Book and tenant association                       |
| .vbooks    | Preserve independent ownership boundaries                  |
| .vbackup   | Validate restoration scope                                 |
| .vdelta    | Reconcile applicable tenant changes                        |
| .vdoc      | Validate applicable document ownership context             |
| .vtemplate | Prevent unintended export of actual membership information |

Tenancy shall not implement these file formats or their encryption algorithms.

Importing a Book must not automatically grant the importing principal institutional authority.

### 34\. Recovery

```text
src/recovery/
├── mod.rs
├── incomplete_provisioning.rs
├── orphaned_organisation.rs
├── orphaned_membership.rs
├── ownership_reconciliation.rs
├── association_reconciliation.rs
├── inconsistent_boundary.rs
├── recovery_plan_binding.rs
├── recovery_checkpoint.rs
└── recovery_verification.rs
```

Recovery shall detect incomplete operations, orphaned records and inconsistent tenant associations.

It must not fabricate membership, restore revoked authority or rewrite financial history.

Security recovery policies and evidence must reuse the existing security component.

### 35\. Retention

```text
src/retention/
├── mod.rs
├── membership_history.rs
├── organisation_history.rs
├── relationship_history.rs
├── ownership_history.rs
├── retention_policy_binding.rs
├── legal_hold_binding.rs
└── disposal_validation.rs
```

Historical tenancy relationships shall remain traceable subject to applicable retention and privacy requirements.

Tenancy shall not independently define statutory retention periods.

### 36\. Events

```text
src/events/
├── mod.rs
├── organisation_created.rs
├── organisation_updated.rs
├── organisation_suspended.rs
├── organisation_reactivated.rs
├── organisation_closed.rs
├── membership_invited.rs
├── membership_activated.rs
├── membership_updated.rs
├── membership_suspended.rs
├── membership_revoked.rs
├── membership_expired.rs
├── ownership_changed.rs
├── book_attached.rs
├── relationship_created.rs
├── relationship_terminated.rs
└── publication_binding.rs
```

Tenancy owns event meaning and payload requirements.

Platform events owns delivery, subscription, retries and publication infrastructure.

Events must not expose confidential tenant information to unauthorised subscribers.

### 37\. Integration boundaries

```text
src/integration/
├── mod.rs
│
├── platform_identity/
│   ├── mod.rs
│   ├── principal_reference.rs
│   └── authentication_evidence_binding.rs
│
├── domain_identity/
│   ├── mod.rs
│   └── legal_identity_reference.rs
│
├── access_control/
│   ├── mod.rs
│   ├── role_assignment_reference.rs
│   ├── membership_attributes.rs
│   └── permission_context.rs
│
├── security/
│   ├── mod.rs
│   ├── tenant_security_context.rs
│   ├── membership_evidence_binding.rs
│   └── obligation_binding.rs
│
├── books/
│   ├── mod.rs
│   ├── book_reference.rs
│   └── association_binding.rs
│
├── admin/
├── documents/
├── equity/
├── accounting/
├── workflow/
├── audit/
├── database/
├── events/
├── cache/
├── offline_sync/
├── runtime/
└── application/
```

The integration tree is a logical map. Actual files must be justified by distinct interfaces.

Integration must not introduce circular dependencies or prohibited direct domain-to-domain imports.

Where another component owns orchestration, the integration belongs there rather than in tenancy.

### 38\. Resource management

```text
src/resources/
├── mod.rs
├── tenant_resource_context.rs
├── resource_budget_binding.rs
├── query_budget_binding.rs
├── traversal_budget_binding.rs
├── pagination_budget.rs
└── resource_exhaustion.rs
```

The crate must scale according to available resources and deployment configuration.

It must not contain arbitrary fixed maximum numbers of organisations, members, Books, subsidiaries or organisational units.

Operational resource limits are still necessary to protect devices and servers from exhaustion. Such limits must be configurable, observable and enforced through authoritative resource-management mechanisms.

### 39\. Migration

```text
src/migration/
├── mod.rs
├── legacy_organisation.rs
├── legacy_membership.rs
├── legacy_roles.rs
├── legacy_membership_key.rs
├── legacy_book_association.rs
├── legacy_access_fallback.rs
├── legacy_detachment.rs
├── migration_validation.rs
├── migration_checkpoint.rs
└── migration_reconciliation.rs
```

Migration shall preserve existing organisation and Book identifiers, valid membership relationships and historical evidence.

Unsafe legacy behaviour must not be preserved merely for backward compatibility.

### 39.1 Existing implementation reconciliation

| Existing behaviour                     | Required change                             |
| -------------------------------------- | ------------------------------------------- |
| Fixed three-role vocabulary            | Reconcile with authoritative access-control |
| Direct Book membership fallback        | Remove for organisation-owned Books         |
| Public unchecked grant()               | Restrict mutation authority                 |
| Separate organisation and owner writes | Atomic creation                             |
| Count-and-update last-owner check      | Transactional invariant                     |
| Fixed 2,000-record queries             | Indexed pagination                          |
| Fixed slug suffix range                | Authoritative uniqueness allocation         |
| Direct clock calls                     | Authoritative time context                  |
| Silent storage-error skipping          | Explicit failure handling                   |
| Ordinary Book detachment               | Retire                                      |
| Concatenated membership key            | Validated structured identity and migration |
| Broad member write eligibility         | Operation-specific authorisation            |

### 40\. Compatibility

```text
src/compatibility/
├── mod.rs
├── legacy_organisation_exports.rs
├── legacy_access_exports.rs
├── legacy_membership_response.rs
├── legacy_role_projection.rs
├── legacy_error_projection.rs
├── legacy_record_mapping.rs
└── contract_version.rs
```

Compatibility shall preserve supported external interfaces where safe.

Where an existing interface permits unsafe authority escalation, security correctness takes precedence over behavioural compatibility.

### 41\. Diagnostics and errors

```text
src/diagnostics/
├── mod.rs
├── tenant_diagnostics.rs
├── membership_diagnostics.rs
├── ownership_diagnostics.rs
├── association_diagnostics.rs
├── isolation_diagnostics.rs
├── lifecycle_diagnostics.rs
└── redacted_projection.rs

src/errors/
├── mod.rs
├── tenant_error.rs
├── organisation_error.rs
├── membership_error.rs
├── ownership_error.rs
├── boundary_error.rs
├── association_error.rs
├── lifecycle_error.rs
├── federation_error.rs
├── conflict_error.rs
└── compatibility_error.rs
```

Errors shall distinguish internal causes while preventing unauthorised tenant discovery through public responses.

Diagnostics must not contain credentials, encryption keys, confidential financial records or unnecessary personal information.

### 42\. Catalog architecture

```text
catalog/
├── organisation_types/
│   ├── schema.json
│   └── registry.json
│
├── relationship_types/
│   ├── schema.json
│   └── registry.json
│
├── membership_profiles/
│   ├── schema.json
│   └── registry.json
│
├── lifecycle_profiles/
│   ├── schema.json
│   └── registry.json
│
└── migrations/
    ├── registry.json
    └── compatibility.json
```

Catalogs shall contain declarative tenancy-specific definitions only.

They must not duplicate Book types, RBAC role definitions, security policies or domain identity legal-form catalogs.

### 43\. Mandatory invariants

| Requirement ID | Normative invariant                                               |
| -------------- | ----------------------------------------------------------------- |
| TEN-INV-001    | Organisation identity remains stable                              |
| TEN-INV-002    | Every active organisation retains valid ownership                 |
| TEN-INV-003    | A Book belongs to at most one organisation                        |
| TEN-INV-004    | Organisation-owned Books require active organisation membership   |
| TEN-INV-005    | Independent Books require applicable direct membership            |
| TEN-INV-006    | No unauthorised third access route exists                         |
| TEN-INV-007    | Membership does not independently grant operation permission      |
| TEN-INV-008    | Revoked membership cannot establish current authority             |
| TEN-INV-009    | Concurrent operations cannot remove every owner                   |
| TEN-INV-010    | Organisation creation and initial ownership are atomic            |
| TEN-INV-011    | Tenant boundaries cannot be changed through arbitrary settings    |
| TEN-INV-012    | Unauthorised tenant information remains protected                 |
| TEN-INV-013    | Membership history remains traceable                              |
| TEN-INV-014    | Institutional relationships do not automatically grant access     |
| TEN-INV-015    | Offline evidence limitations remain explicit                      |
| TEN-INV-016    | Tenant failures remain appropriately isolated                     |
| TEN-INV-017    | Tenant context derives from authoritative evidence                |
| TEN-INV-018    | Membership does not independently grant decryption authority      |
| TEN-INV-019    | Tenancy cannot override financial invariants                      |
| TEN-INV-020    | Independent deployments retain sovereignty                        |
| TEN-INV-021    | Ownership changes require applicable authority                    |
| TEN-INV-022    | Recovery cannot fabricate authority                               |
| TEN-INV-023    | Imports cannot silently change ownership                          |
| TEN-INV-024    | Cross-tenant references cannot bypass isolation                   |
| TEN-INV-025    | No arbitrary hardcoded scalability limits                         |
| TEN-INV-026    | Membership changes preserve required historical evidence          |
| TEN-INV-027    | Invalid lifecycle transitions are refused                         |
| TEN-INV-028    | Missing mandatory authority evidence prevents protected execution |
| TEN-INV-029    | Tenant operations preserve ledger history                         |
| TEN-INV-030    | All authoritative responsibilities have one owner                 |

### 44\. Non-functional requirements

| Characteristic       | Required design                                              |
| -------------------- | ------------------------------------------------------------ |
| Correctness          | Valid institutional relationships                            |
| Atomicity            | Complete or safely aborted authority changes                 |
| Consistency          | Preserved tenancy invariants                                 |
| Isolation            | Independent tenant boundaries                                |
| Durability           | Persistent membership and ownership changes                  |
| Determinism          | Reproducible resolution from equivalent authoritative inputs |
| Idempotency          | Safe operation retries                                       |
| Traceability         | Historical authority evidence                                |
| Recoverability       | Verified restoration and reconciliation                      |
| Scalability          | Resource-aware indexed operations                            |
| Privacy              | Minimal authorised disclosure                                |
| Security             | Integration with zero-trust requirements                     |
| Portability          | Independent deployment and Book transfer                     |
| Extensibility        | Declarative institutional definitions                        |
| Interoperability     | Versioned authoritative contracts                            |
| Maintainability      | Distinct responsibilities and documented interfaces          |
| Accessibility        | Stable accessible metadata for consuming interfaces          |
| Internationalisation | Unicode names and jurisdiction-neutral semantics             |
| Sovereignty          | No mandatory central organisational registry                 |

### 45\. User experience integration

The user interface shall be implemented outside tenancy.

Tenancy shall provide authorised organisation and membership projections to support interfaces such as the following.

### Organisations

Illustrative organisation selector

Mukandara Holdings

Owner · 3 Books

Community Association

Member · 1 Book

Research Foundation

Auditor · 2 authorised Books

Independent Books

Personal Book

Household Book

The interface must distinguish independent Books from organisation-owned Books.

Membership in multiple organisations must not cause their data, permissions or configuration to become mixed.

### 46\. Machine-readable contracts

```text
contracts/
├── schemas/
│   ├── tenant.schema.json
│   ├── organisation.schema.json
│   ├── organisational-unit.schema.json
│   ├── membership.schema.json
│   ├── invitation.schema.json
│   ├── ownership.schema.json
│   ├── tenant-context.schema.json
│   ├── book-association.schema.json
│   ├── organisation-relationship.schema.json
│   └── federation-relationship.schema.json
│
├── state_machines/
│   ├── organisation-lifecycle.json
│   ├── membership-lifecycle.json
│   ├── invitation-lifecycle.json
│   ├── ownership-transfer.json
│   └── federation-lifecycle.json
│
├── requirements/
│   ├── invariants.json
│   ├── isolation-requirements.json
│   ├── security-bindings.json
│   └── acceptance-criteria.json
│
└── compatibility/
    ├── legacy-mappings.json
    └── supported-versions.json
```

These contracts shall reference authoritative repository-wide schemas where they already exist.

A second independently maintained wire schema for the same interface is prohibited.

### 47\. Specifications

```text
specifications/
├── TENANT-BOUNDARY-SPEC.md
├── ORGANISATION-SPEC.md
├── MEMBERSHIP-SPEC.md
├── OWNERSHIP-SPEC.md
├── BOOK-ASSOCIATION-SPEC.md
├── ACCESS-RESOLUTION-SPEC.md
├── ISOLATION-SPEC.md
├── OFFLINE-TENANCY-SPEC.md
└── FEDERATION-SPEC.md
```

Specifications shall define precise algorithms, transitions and interoperable behaviour.

They shall only be separate documents where their content is sufficiently distinct from the master design and normative contract.

### 48\. Complete documentation architecture

All documentation categories previously discussed shall be incorporated.

```text
rust/crates/platform/tenancy/
├── AGENTS.md
├── Cargo.toml
├── README.md
├── TENANCY-DESIGN.md
├── TENANCY-CONTRACT.md
├── CHANGELOG.md
│
└── docs/
    ├── RESPONSIBILITY_BOUNDARIES.md
    ├── DEPENDENCY_CONTRACT.md
    ├── DATA_MODEL.md
    ├── INVARIANTS.md
    │
    ├── TENANT_MODEL.md
    ├── ORGANISATION_MODEL.md
    ├── ORGANISATION_TYPES.md
    ├── ORGANISATIONAL_UNITS.md
    ├── ORGANISATION_RELATIONSHIPS.md
    ├── MEMBERSHIP_MODEL.md
    ├── MEMBERSHIP_LIFECYCLE.md
    ├── INVITATIONS.md
    ├── OWNERSHIP.md
    ├── SUCCESSION.md
    ├── BOOK_ASSOCIATIONS.md
    ├── TENANT_CONTEXT.md
    ├── TENANT_BOUNDARIES.md
    ├── TENANT_ISOLATION.md
    ├── ACCESS_RESOLUTION.md
    ├── TENANT_DISCOVERY.md
    ├── TENANT_LIFECYCLE.md
    ├── PROVISIONING.md
    ├── FEDERATION.md
    ├── CROSS_TENANT_COLLABORATION.md
    │
    ├── SECURITY_INTEGRATION.md
    ├── PLATFORM_IDENTITY_INTEGRATION.md
    ├── DOMAIN_IDENTITY_INTEGRATION.md
    ├── ACCESS_CONTROL_INTEGRATION.md
    ├── ADMIN_INTEGRATION.md
    ├── BOOKS_INTEGRATION.md
    ├── DOCUMENTS_INTEGRATION.md
    ├── COMPLIANCE_INTEGRATION.md
    ├── EQUITY_BOUNDARIES.md
    ├── LEDGER_BOUNDARIES.md
    ├── DATABASE_INTEGRATION.md
    ├── EVENTS_INTEGRATION.md
    ├── APPLICATION_INTEGRATION.md
    │
    ├── OFFLINE_INTEGRATION.md
    ├── SYNCHRONISATION.md
    ├── PORTABILITY.md
    ├── RECOVERY.md
    ├── RETENTION.md
    ├── CONCURRENCY.md
    ├── RESOURCE_MANAGEMENT.md
    ├── MIGRATION.md
    ├── COMPATIBILITY.md
    ├── PERFORMANCE.md
    ├── VERIFICATION.md
    ├── IMPLEMENTATION_PLAN.md
    ├── READINESS.md
    │
    ├── architecture/
    ├── subsystems/
    ├── components/
    ├── operations/
    └── evidence/
```

### 49\. Required contents of root documents

| Document            | Mandatory contents                                                                                               |
| ------------------- | ---------------------------------------------------------------------------------------------------------------- |
| AGENTS.md           | Engineering rules, ownership, dependency restrictions, implementation gates, testing and completion requirements |
| Cargo.toml          | Package identity, justified dependencies, features, targets and applicable workspace configuration               |
| README.md           | Purpose, current capabilities, status, usage, architecture, testing, limitations and documentation references    |
| TENANCY-DESIGN.md   | Complete master architecture, baseline evidence, subsystem design and implementation direction                   |
| TENANCY-CONTRACT.md | Normative requirements, invariants, interfaces, operation semantics, acceptance and freeze criteria              |
| CHANGELOG.md        | Design changes, implementation changes, security fixes, migrations and compatibility changes                     |

The master design shall not be rewritten whenever an individual implementation detail changes. Controlled revisions and authoritative component contracts shall govern evolution.

### 50\. Required contents of specialised documents

| Document                      | Required specification                                                              |
| ----------------------------- | ----------------------------------------------------------------------------------- |
| RESPONSIBILITY_BOUNDARIES.md  | Authoritative owners, prohibited duplication and responsibility transfers           |
| DEPENDENCY_CONTRACT.md        | Every dependency, permitted direction, consumed interfaces and failure requirements |
| DATA_MODEL.md                 | Records, fields, references, uniqueness, validity, revisions and persistence        |
| INVARIANTS.md                 | Stable requirement IDs, guarantees and corresponding verification                   |
| TENANT_MODEL.md               | Tenant abstraction, identity and namespace                                          |
| ORGANISATION_MODEL.md         | Organisation structure and record semantics                                         |
| ORGANISATION_TYPES.md         | Declarative extensibility and type compatibility                                    |
| ORGANISATIONAL_UNITS.md       | Internal units, hierarchy and boundary distinction                                  |
| ORGANISATION_RELATIONSHIPS.md | Institutional relationships and cross-tenant restrictions                           |
| MEMBERSHIP_MODEL.md           | Membership records, authority references and uniqueness                             |
| MEMBERSHIP_LIFECYCLE.md       | Valid transitions, revocation and expiration                                        |
| INVITATIONS.md                | Issuance, recipient binding, acceptance and termination                             |
| OWNERSHIP.md                  | Stewardship, transfer and last-owner protection                                     |
| SUCCESSION.md                 | Institutional continuity and authoritative evidence                                 |
| BOOK_ASSOCIATIONS.md          | Attachment, ownership, uniqueness and detachment retirement                         |
| TENANT_CONTEXT.md             | Authoritative context resolution and evidence                                       |
| TENANT_BOUNDARIES.md          | Organisation and independent Book boundaries                                        |
| TENANT_ISOLATION.md           | Data, storage, events, caches and background-job isolation                          |
| ACCESS_RESOLUTION.md          | Membership eligibility and integration with security                                |
| TENANT_DISCOVERY.md           | Authorised discovery and privacy                                                    |
| TENANT_LIFECYCLE.md           | Provisioning through retirement                                                     |
| PROVISIONING.md               | Atomic establishment, recovery and verification                                     |
| FEDERATION.md                 | Sovereign namespaces, participation and trust bindings                              |
| CROSS_TENANT_COLLABORATION.md | Explicit collaboration without boundary bypass                                      |

### 51\. Required integration documents

| Document                         | Required contents                                                                  |
| -------------------------------- | ---------------------------------------------------------------------------------- |
| SECURITY_INTEGRATION.md          | Existing security contract bindings, obligations, evidence and protective policies |
| PLATFORM_IDENTITY_INTEGRATION.md | Authenticated principal references and authentication evidence                     |
| DOMAIN_IDENTITY_INTEGRATION.md   | Legal identity, organisation verification and institutional evidence               |
| ACCESS_CONTROL_INTEGRATION.md    | RBAC assignments, ABAC attributes and permission context                           |
| ADMIN_INTEGRATION.md             | Administrative operation boundaries and configuration ownership                    |
| BOOKS_INTEGRATION.md             | Book associations, lifecycle, encrypted formats and restoration                    |
| DOCUMENTS_INTEGRATION.md         | Institutional and membership evidence references                                   |
| COMPLIANCE_INTEGRATION.md        | Applicable regulatory obligations and retention requirements                       |
| EQUITY_BOUNDARIES.md             | Separation of platform stewardship from financial ownership                        |
| LEDGER_BOUNDARIES.md             | Financial record isolation and prohibition of ledger duplication                   |
| DATABASE_INTEGRATION.md          | Persistence, transactions, indexing and isolation requirements                     |
| EVENTS_INTEGRATION.md            | Event semantics, publication and authorised delivery                               |
| APPLICATION_INTEGRATION.md       | Cross-component orchestration and execution boundaries                             |

### 52\. Required operational documents

| Document               | Required contents                                             |
| ---------------------- | ------------------------------------------------------------- |
| OFFLINE_INTEGRATION.md | Local authority, cached evidence and disconnected operation   |
| SYNCHRONISATION.md     | Replication semantics and conflict requirements               |
| PORTABILITY.md         | Export, import, namespaces and ownership preservation         |
| RECOVERY.md            | Failure recovery and inconsistent relationship reconciliation |
| RETENTION.md           | Historical records, legal hold and disposal bindings          |
| CONCURRENCY.md         | Atomicity, revisions, race prevention and idempotency         |
| RESOURCE_MANAGEMENT.md | Resource budgets and exhaustion behaviour                     |
| MIGRATION.md           | Legacy mappings, sequencing and migration verification        |
| COMPATIBILITY.md       | Supported interfaces, deprecation and security exceptions     |
| PERFORMANCE.md         | Complexity, scalability, benchmarks and measured limits       |
| VERIFICATION.md        | Test specifications, acceptance criteria and evidence         |
| IMPLEMENTATION_PLAN.md | Dependency-first implementation phases                        |
| READINESS.md           | D0–D7 evidence, blockers, decisions and freeze status         |

### 53\. Individual component documentation

Every approved source directory and file shall have an applicable design or implementation contract.

```text
docs/components/
├── LIB-CONTRACT.md
├── ACCESS-LEGACY-CONTRACT.md
├── ORGANISATION-LEGACY-CONTRACT.md
│
├── foundation/
│   ├── DESIGN.md
│   ├── TENANT-REFERENCE-CONTRACT.md
│   ├── ORGANISATION-REFERENCE-CONTRACT.md
│   └── ...
│
├── membership/
│   ├── DESIGN.md
│   ├── MEMBERSHIP-CONTRACT.md
│   ├── MEMBERSHIP-REGISTRY-CONTRACT.md
│   │
│   ├── lifecycle/
│   │   ├── DESIGN.md
│   │   ├── ACTIVATION-CONTRACT.md
│   │   ├── SUSPENSION-CONTRACT.md
│   │   ├── REVOCATION-CONTRACT.md
│   │   └── ...
│   │
│   └── validation/
│       ├── DESIGN.md
│       └── ...
│
└── ...
```

The ellipses indicate the remaining mirrored source modules, not approved placeholder files.

### 53.1 Mandatory per-file contract structure

Every file contract shall specify:

```text
FILE_PATH
COMPONENT_ID
PURPOSE
STATUS
AUTHORITATIVE_OWNERSHIP
SCOPE
NON_SCOPE
DEPENDENCIES
CONSUMERS
PUBLIC_INTERFACES
INPUTS
OUTPUTS
PRECONDITIONS
POSTCONDITIONS
INVARIANTS
ALGORITHMS
STATE_TRANSITIONS
PERSISTENCE
TRANSACTIONAL_REQUIREMENTS
CONCURRENCY
IDEMPOTENCY
DETERMINISM
SECURITY
PRIVACY
OFFLINE_BEHAVIOUR
RESOURCE_REQUIREMENTS
SCALABILITY
FAILURE_SEMANTICS
RECOVERY
COMPATIBILITY
OBSERVABILITY
TEST_REQUIREMENTS
ACCEPTANCE_CRITERIA
FREEZE_CRITERIA
TRACEABILITY
```

Existing repository-mandated file headers and documentation standards take precedence where they prescribe additional requirements.

### 54\. Testing architecture

```text
tests/
├── unit/
├── integration/
├── conformance/
├── organisation/
├── organisation_types/
├── organisational_units/
├── membership/
├── invitations/
├── ownership/
├── succession/
├── book_associations/
├── tenant_context/
├── tenant_boundaries/
├── isolation/
├── access_resolution/
├── tenant_discovery/
├── hierarchy/
├── federation/
├── collaboration/
├── lifecycle/
├── provisioning/
├── security/
├── concurrency/
├── atomicity/
├── idempotency/
├── offline/
├── synchronisation/
├── portability/
├── migration/
├── compatibility/
├── fault_injection/
├── recovery/
├── property/
├── fuzz/
└── scale/
```

Tests must verify behaviour, not merely the existence of files or successful compilation.

### 55\. Critical acceptance scenarios

| Scenario                                                 | Expected result                           |
| -------------------------------------------------------- | ----------------------------------------- |
| Former organisation member retains old Book membership   | Access refused                            |
| Stranger supplies a valid organisation identifier        | No unauthorised disclosure                |
| Existing Book is attached to another organisation        | Rejected                                  |
| Two owners are concurrently demoted                      | At least one valid owner remains          |
| Initial ownership creation fails                         | No active ownerless organisation          |
| Administrator attempts unauthorised ownership escalation | Rejected                                  |
| Organisation exceeds 2,000 members                       | Correct paginated operation               |
| Multiple organisations share a name                      | Independent identities and valid slugs    |
| Organisation is suspended                                | Applicable restrictions enforced          |
| Membership is revoked                                    | Current authoritative access refused      |
| Offline authority conflicts with remote revocation       | Explicit reconciliation                   |
| Parent organisation requests subsidiary records          | Explicit authorisation required           |
| Imported Book names an unrelated organisation            | No automatic association                  |
| Member attempts to bypass security approval              | Execution refused                         |
| Administrator lacks Book decryption authority            | Encrypted content remains protected       |
| Database fails during ownership transfer                 | Consistent state or verified recovery     |
| Tenant identifier is forged by a client                  | Authoritative validation fails            |
| Hierarchy contains a cycle                               | Invalid relationship refused              |
| One tenant experiences resource exhaustion               | Unrelated tenants appropriately protected |
| Tenant operation attempts to modify ledger history       | Refused                                   |

### 56\. Benchmarks

```text
benches/
├── organisation_lookup.rs
├── organisation_creation.rs
├── membership_lookup.rs
├── membership_listing.rs
├── membership_mutation.rs
├── tenant_resolution.rs
├── book_access_resolution.rs
├── hierarchy_resolution.rs
├── concurrent_membership_updates.rs
├── ownership_validation.rs
├── tenant_isolation.rs
├── large_organisation.rs
├── federation_resolution.rs
└── offline_reconciliation.rs
```

Benchmarks shall measure latency, throughput, memory consumption, storage behaviour and scalability under representative deployment profiles.

No production capacity shall be claimed without measured evidence.

### 57\. Fixtures

```text
fixtures/
├── organisations/
├── memberships/
├── invitations/
├── ownership/
├── relationships/
├── book_associations/
├── tenant_contexts/
├── federation/
├── legacy_records/
├── migration/
├── concurrency/
├── corrupted_records/
└── security/
```

Fixtures must use synthetic data and must not contain real user credentials or confidential information.

### 58\. Examples

```text
examples/
├── create_organisation.rs
├── resolve_tenant_context.rs
├── invite_member.rs
├── revoke_membership.rs
├── attach_independent_book.rs
├── resolve_book_membership.rs
├── list_authorised_organisations.rs
├── transfer_stewardship.rs
└── reconcile_offline_membership.rs
```

Examples must use supported public interfaces and must not demonstrate bypassing security enforcement.

### 59\. Implementation plan

1

Phase 1 — Repository reconciliation

Inspect governance, ADRs, consumers, security contracts and existing interfaces.

2

Phase 2 — Critical correctness fixes

Remove unsafe membership fallback, prevent reassignment and reconcile detachment.

3

Phase 3 — Transactional guarantees

Protect initial ownership, concurrent last-owner operations and membership mutations.

4

Phase 4 — Foundation and persistence

Introduce typed contracts, indexed lookup, pagination and authoritative uniqueness.

5

Phase 5 — Organisation infrastructure

Expand organisation records, lifecycle, units and relationships.

6

Phase 6 — Membership infrastructure

Implement invitations, activation, suspension, revocation and historical evidence.

7

Phase 7 — Ownership and succession

Establish controlled stewardship changes and institutional continuity.

8

Phase 8 — Tenant isolation

Establish authoritative context and resource boundary contracts.

9

Phase 9 — Component integration

Integrate identity, access-control, security, Books, admin and application.

10

Phase 10 — Offline and federation

Reconcile synchronisation, sovereign participation and collaboration.

11

Phase 11 — Portability and recovery

Integrate encrypted Book formats, restoration and migration.

12

Phase 12 — Verification and readiness

Complete file contracts, tests, benchmarks, evidence and readiness assessment.

Each phase must identify exact files, prerequisite requirements, expected deliverables, tests, acceptance criteria and verification evidence before implementation.

### 60\. Documentation traceability

Master tenancy design

Normative requirement

Subsystem specification

Individual file contract

Rust implementation

Verification test

Execution evidence and commit

Readiness assessment

Every mandatory requirement must be traceable to its implementation and verification evidence.

Documentation volume alone does not establish readiness.

### 61\. Production freeze criteria

The tenancy crate shall not be declared production-ready until applicable requirements are satisfied.

### Production acceptance checklist

0/18 reviewed

All tenant-boundary invariants verified

Unsafe direct membership fallback eliminated

Unauthorised Book reassignment prevented

Ordinary detachment reconciled and retired

Organisation creation atomicity verified

Concurrent last-owner protection verified

Membership revocation implemented and tested

Security contract integration verified

RBAC and ABAC integration verified

Database isolation and persistence verified

Offline reconciliation verified

Migration and compatibility verified

Cross-tenant isolation tested end to end

Resource and scalability requirements measured

All approved file contracts completed

Gateway and runtime consumers reconciled

No unresolved critical or high-severity release blockers

Required CI and verification checks passed

This checklist is for manual review. Selecting an item does not establish technical verification.

### 62\. Current readiness and evidence

| Assessment                                  | Status              |
| ------------------------------------------- | ------------------- |
| Existing crate identified                   | Verified            |
| Existing manifest inspected                 | Verified            |
| All existing tenancy source files read      | Verified            |
| Existing source-level weaknesses identified | Completed           |
| Expanded logical architecture               | Proposed            |
| Responsibility boundaries                   | Proposed            |
| Documentation architecture                  | Specified           |
| Individual implementation contracts         | Pending             |
| Full consumer inspection                    | Pending             |
| Current ADR reconciliation                  | Pending             |
| Local security contract reconciliation      | Pending             |
| Existing tests executed                     | No                  |
| New implementation completed                | No                  |
| Repository modifications                    | None                |
| D4 readiness                                | Not yet certified   |
| Production readiness                        | Not yet established |

### 63\. Final architectural position

The tenancy crate shall remain:

```text
rust/crates/platform/tenancy/
```

With the existing package identity:

```text
vimbai_tenancy
```

Its authoritative master documents shall be:

```text
TENANCY-DESIGN.md
TENANCY-CONTRACT.md
```

Its central architectural purpose shall be:

> To establish, preserve and resolve authoritative institutional boundaries, organisational memberships and Book ownership relationships across independent, offline, distributed, self-hosted and federated Vimbai deployments.

Tenancy shall protect the institutional boundaries within which financial operations occur. Ledger-core shall protect the correctness and integrity of those financial operations.

Neither shall duplicate the other.

This design incorporates the documentation standards and component boundaries we discussed. The existing tenancy source was inspected rather than guessed. The expanded directory structure is proposed, and the exact dependency graph, current governance requirements, downstream consumers and locally implemented security interfaces must still be reconciled before the design can be frozen at D4.



## TRUST design upgrade: implementation handoff

For protected Books, reject detach through direct, batch, offline replay and migration entry points before modifying association, membership, indexes or durable success receipts; preserve historical detachment facts. A successor has a distinct Book identity and authorized lineage, not inherited grants.

See [repository adoption and verification](../../../../review/BATCH-118-REPOSITORY-ADOPTION.md). The existing design above is retained verbatim. These additions are proposed requirements, not runtime evidence or blanket supersession.

**Batch 093 implementation handoff reconciliation.** Same verified owning subject and Book required for profile-only change; directory association is not entity ownership. See [operation contracts](../../../../review/BATCH-093-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-093-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 044 implementation handoff reconciliation.** Book association, identities and membership are read under current generation on reconnect. Enrolled-at-capture is not authorization to publish after revocation, nor grant of cross-Book or financial scope. See [operation contracts](../../../../review/BATCH-044-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-044-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 042 reconciliation.** Added 23 [path-mapped candidate designs](../../../../review/BATCH-042-EXACT-DESIGN-INDEX.md) and a separate [synthetic acceptance register](../../../../review/BATCH-042-ACCEPTANCE-INDEX.md). Membership and exact Book association establish scoped tenant context only. Access Control and Security own permission and protection decisions. Readiness remains NotRun until existing behavior and target acceptance are checked. Existing master content is retained verbatim.

**Batch 105 reconciliation.** Preserve IDs and membership edges without interpreting duplicate labels or restored credentials as authority. See [depth review](../../../../review/BATCH-105-MIGRATION-ACTIVATION-PACKET.md).


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/crates/platform/tenancy/TENANCY-DESIGN.md:787](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/tenancy/TENANCY-DESIGN.md#L787).

Observed source: Pinned master explicitly assigns institutional association to Tenancy, with separate owner boundaries and no runtime qualification from design assertions.

Required boundary: The recorded institution-to-Book association identifies exact Book, institution and revision; a missing current scope or owner qualification blocks any proposed association change. Prior records and original identities are retained and historical Rev167 path totals are not current completion or runtime proof.

**File-specific proposed acceptance (NotRun):** Toy Books A and B share label but distinct identities; candidate association for A references organisation O and lacks current owner qualification. Report remains proposed/blocked, A and B descriptors unchanged, no association, access or movement of financial effects inferred.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns protected ownership transition protocol and membership authority. The original design below is preserved from the repository.

## Does not own

This file does not own upstream sources, grant issuance, journal durability, or independent settlement.

## Invariants

Revision 75 source evidence: Pinned source rust/crates/platform/tenancy/TENANCY-DESIGN.md (blob 80ecef0492b61ce14f3fa9668461d98a8460a7a3): Pinned Tenancy master requires recipient-bound scoped revocable invitations and assigns delivery elsewhere.

Required behavior: Treat organization invitation authority, Book invite, notification and cryptographic target eligibility as independent qualified owner responses.

Revision 73 source evidence: Pinned source rust/crates/platform/tenancy/TENANCY-DESIGN.md (blob 80ecef0492b61ce14f3fa9668461d98a8460a7a3): The master requires atomic last-owner and active org membership on protected associated Books.

Required behavior: Keep protected rules independent of Book classification, archival rights and ordinary compatibility fallback.

Revision 45 source observation at 2187ba166dcc (blob 80ecef0492b61ce14f3fa9668461d98a8460a7a3): Tenancy has compiled access and organisation modules.

Proposed protected behavior: Independent Book uses Book membership; associated protected Book uses active organisation membership only.

Revision 21, source observation at 2187ba166dcc (Git blob 80ecef0492b61ce14f3fa9668461d98a8460a7a3): The existing design calls for retirement of ordinary detachment; the pin still exposes legacy attach and detach implementations.

Proposed protected behavior: Use compatibility and protected admission as separate lanes. Initial association must have authorization from both authority boundaries and an expected revision; an already associated protected Book cannot be detached back to a personal Book. Institutional succession links old and new Books only after owner-approved transfer of eligible records, with prior history untouched and no inferred movement of debts, stock, or funds.

Preserve existing behavior and public names unless separate migration evidence qualifies a change.

## Integration

```text
scoped owner evidence
   ↓
rust/crates/platform/tenancy/TENANCY-DESIGN.md
   ↓
authorized consumer
```

## Scalability

No semantic limit is imposed on eligible records or exact quantity precision. Bound working sets by explicit per-scope budgets.

## Determinism

Freeze policy and evidence versions; order scoped effects by stable identity.

## Resource safety

Use Safe Rust and native concurrency in the implementation. Do not keep database locks during external lookups.

## Errors

Refusal, stale revision, conflict and unknown outcome have separate meanings.

## Serialization

Keep scope, canonical effect digest, authority revision and proof type distinct. Exclude secrets and raw claims from evidence projections.

Protected representation: Preserve source and successor IDs, association revisions, approvals, history cut, evidence exclusions and writer generations. Never revive old grants as part of restoration.

Keep typed scope, exact values and immutable evidence identifiers.

## Testing

Proposed acceptance IDs TA01, TA02, TA03 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs BT01, BT05, BT06, BT07, BT08, BT19 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Keep compatibility tests passing. Proposed cases are NotRun.

BK73-09 (NotRun): Open an archived Book with eligible read access but a revoked former member or writer is named in the package. Expected: History may stage read-only; current authoritative membership and writer fence are never inherited. BK73-10 (NotRun): Two tenants race to attach the same previously independent Book to different organisations. Expected: One authorised association at most; losing request does not expose destination data or leave dual ownership. BK73-11 (NotRun): Two operators concurrently remove the last two valid institutional owners. Expected: At least one valid authorised owner remains; denied operation cannot undermine history or report success. BK73-12 (NotRun): Revoked organisation member retains a direct Book membership and tries protected and ordinary operations. Expected: Protected operations deny without current org membership; migration preserves legacy route compatibility only where safe and tracks retirement explicitly.

IN75-01 (NotRun): An authorized sender invites an existing Vimbai user using the in-app channel. Expected: The intended signed-in recipient receives one private inbox copy. Accepting requires current owner evidence; sending itself doesn't grant access. IN75-07 (NotRun): An invite reaches expiry or is revoked between queue and eventual receipt. Expected: Recheck before send and acceptance; no grant after expiry/revocation. Preserve qualified notice history. IN75-08 (NotRun): User forwards an invitation or leaves it opened on a different signed-in account. Expected: Protected artifacts remain inaccessible. Only recipient-bound valid owner flow can accept; opening a link proves nothing.


---



### Revision 21: protected authority and transition protocol

At the pinned commit, ADR-010 calls for organization-only access for
associated Books and does not offer ordinary detachment. The compatibility
resolver still falls back to Book membership and compatibility routes still
expose attachment and detachment. The existing protected ledger membership
check already rejects that fallback. Do not claim the compatibility paths
implement the ADR. Preserve their recorded history and qualify any broader
route retirement separately.

| Action | Required current evidence | Effect |
|---|---|---|
| Independent Book access | Authenticated account/session and active matching Book membership; current policy for requested action. | Read or write only the named Book and allowed projection. |
| Associated protected Book access | Active matching membership in the one current owning organization; applicable grant and Security obligations. | No older Book membership or unrelated organization can substitute. |
| Approved initial association | Current independent Book authority, destination organization administrator, current consent/approval, expected Book revision and both active account scopes. | Commit one association and advance authority generation. Never overwrite an already associated Book under this command. |
| Protected ordinary detachment | No admitted authorization path. | Refuse without mutation. |
| Institutional succession | Distinct authorized source and successor, exact original history cut, approved transfer scope and per-owner evidence. | Create a linked successor without clearing the original association or moving legal ownership, balances or liabilities by implication. |
| Restore or writer promotion | Verified artifact and isolate receipt for restore; current membership, security decision and prior writer fencing for promotion. | Restore is read-only; promotion alone creates a new writer generation. |

1. Form versioned intent with tenant/Book, actor, operation kind, immutable
   operation ID, old and proposed association kinds, expected association
   revision, applicable owner grant revisions, and payload digest. Omit
   inapplicable fields rather than letting absence select a default actor or
   organization. Check account/session and current policy as separate facts.
2. Lock the association or claim its compare-and-set revision inside the
   durable authority transaction. Check current owner set, authority generation,
   eligible membership, assurance and any outstanding handoff fence. Never
   infer the active owner set from a capped page. Mutation and committed owner
   receipt are visible together. Release the lock before notifications or
   long-running artifact operations.
3. The activation generation is monotonic and compared even if the same
   organization or device is later restored. Push, invitations, confirmation,
   reporting export and recovery use their own eligibility checks, all reading
   the same owner generation rather than building their own alternate rule.
4. On a lost reply, resolve (scope, operation kind, operation ID) against the
   owner: committed plus equal fingerprint returns the original receipt;
   mismatch returns Conflict; unavailable evidence remains Unknown.
   No fresh key or duplicate association is created by guessing an outcome.
5. For succession across authorities, keep source history readable and freeze
   the intended scope before staging; the destination stays private and
   read-only until independent verified import and activation receipts exist.
   A failed step permits authorized resumption, not dual active authority for
   migrated records. Disable automatic transfer for a record whose owner
   approval, lineage or verified balances are incomplete. Record exclusions
   without disclosing their protected contents.
6. The six Book profiles share this policy. Treat any compatibility behavior
   that diverges from ADR-010 as an open migration item until its replacement
   passes coexistence and recovery tests; do not quietly remove old routes or
   declare all deployments migrated.


#### Revision 73: Book identity and authority evidence

Pinned source rust/crates/platform/tenancy/TENANCY-DESIGN.md (blob 80ecef0492b61ce14f3fa9668461d98a8460a7a3): The master requires atomic last-owner and active org membership on protected associated Books.

Proposed: Keep protected rules independent of Book classification, archival rights and ordinary compatibility fallback.

Acceptance: BK73-09 (NotRun): Open an archived Book with eligible read access but a revoked former member or writer is named in the package. Expected: History may stage read-only; current authoritative membership and writer fence are never inherited. BK73-10 (NotRun): Two tenants race to attach the same previously independent Book to different organisations. Expected: One authorised association at most; losing request does not expose destination data or leave dual ownership. BK73-11 (NotRun): Two operators concurrently remove the last two valid institutional owners. Expected: At least one valid authorised owner remains; denied operation cannot undermine history or report success. BK73-12 (NotRun): Revoked organisation member retains a direct Book membership and tries protected and ordinary operations. Expected: Protected operations deny without current org membership; migration preserves legacy route compatibility only where safe and tracks retirement explicitly.

#### Revision 73: Book ownership independent of launch profile

The institutional association is authoritative in Tenancy, separate from Book descriptor, commercial scope and financial ownership. For a protected organization-owned Book, require active current membership in the exact organization. Independent Books use their qualified direct membership; unknown relation must remain indeterminate. Access Control and Security still decide permission and protections. Document and preserve safe legacy compatibility without elevating its direct-membership fallback into protected authority.

Use original action identity and digest, exact source and destination, and current ownership, association and policy revisions for authorized attachment. Only one destination association may become active. Where storage cannot prove shared atomic ownership, retain explicitly staged state and do not label it complete. Last-owner protection must be checked and committed atomically. A restored archive preserves old roles as history and never reenables revoked access. Exact association and entity links, not totals or checksums alone, determine consistency at migration and restore.


#### Revision 75: Recipient and condition evidence

Pinned source rust/crates/platform/tenancy/TENANCY-DESIGN.md (blob 80ecef0492b61ce14f3fa9668461d98a8460a7a3): Pinned Tenancy master requires recipient-bound scoped revocable invitations and assigns delivery elsewhere.

Proposed: Treat organization invitation authority, Book invite, notification and cryptographic target eligibility as independent qualified owner responses.

Acceptance: IN75-01 (NotRun): An authorized sender invites an existing Vimbai user using the in-app channel. Expected: The intended signed-in recipient receives one private inbox copy. Accepting requires current owner evidence; sending itself doesn't grant access. IN75-07 (NotRun): An invite reaches expiry or is revoked between queue and eventual receipt. Expected: Recheck before send and acceptance; no grant after expiry/revocation. Preserve qualified notice history. IN75-08 (NotRun): User forwards an invitation or leaves it opened on a different signed-in account. Expected: Protected artifacts remain inaccessible. Only recipient-bound valid owner flow can accept; opening a link proves nothing.

### Rev167: Tenancy file-level implementation readiness

The pinned map contains 531 Rust paths. This overlay adds the remaining 407 colocated contracts and preserves original source and design content. [Acceptance and compatibility](TENANCY-ACCEPTANCE-167.md) documents the qualified boundary; new acceptance is NotRun. Legacy implementation remains unchanged. No source or workflow changed.
