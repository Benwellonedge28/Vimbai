**Status:** design specification. It is not evidence that anything described here is implemented.

### VIMBAI PLATFORM ADMINISTRATION

### Comprehensive architecture, engineering and implementation design

Target document: `rust/crates/platform/admin/ADMIN-DESIGN.md` Existing package: `vimbai_service_admin` Target design readiness: D4 Architectural classification: Platform administrative control plane Implementation strategy: Expansion and reconciliation of the existing crate.

### PART I — PURPOSE AND GOVERNING PRINCIPLES

### 1\. Purpose

Vimbai Platform Administration shall provide a universal, extensible, secure, resilient and independently operable administrative control plane for Vimbai.

It shall support administration across:

* Individual offline installations.

* Personal, household and community Books.

* Businesses and multinational enterprises.

* Governments and international organisations.

* Independent self-hosted installations.

* Managed cloud deployments.

* Federated and distributed infrastructure.

Adding a Book type, service, feature, deployment configuration or administrative capability shall not require rewriting the administration engine.

The crate shall coordinate administrative operations while preserving the authoritative ownership of every other Vimbai component.

Administrative authority shall never override financial correctness, cryptographic protection, tenant isolation or mandatory security requirements.

### 2\. Governing engineering requirements

The expanded crate shall follow Vimbai's established engineering principles.

| Principle                      | Administrative requirement                                           |
| ------------------------------ | -------------------------------------------------------------------- |
| Safe Rust                      | #![forbid(unsafe_code)]                                              |
| Single authoritative ownership | No competing implementation of another crate's responsibilities      |
| Offline-first                  | Local administration without mandatory internet connectivity         |
| Sovereignty                    | Independent administrative authorities                               |
| Privacy-first                  | Minimum necessary administrative data access                         |
| Zero-trust                     | Every protected operation requires authoritative security evaluation |
| Configurability                | No arbitrary hardcoded operational limits                            |
| Determinism                    | Reproducible configuration and rollout resolution                    |
| Atomicity                      | Administrative changes remain internally consistent                  |
| Durability                     | Committed changes survive supported failures                         |
| Idempotency                    | Retried operations do not create unintended duplicate effects        |
| Traceability                   | Administrative changes retain authoritative actor evidence           |
| Recoverability                 | Interrupted operations reconcile safely                              |
| Scalability                    | Support resource-constrained and distributed installations           |
| Database neutrality            | Reuse authoritative database adapters                                |
| Compatibility                  | Preserve safe existing interfaces and records                        |
| Extensibility                  | New capabilities can be registered without engine rewrites           |
| Financial integrity            | Administrative operations cannot bypass ledger invariants            |

### PART II — VERIFIED REPOSITORY BASELINE

### 3\. Repository inspection

Repository: [Benwellonedge28/Vimbai](https://github.com/Benwellonedge28/Vimbai)

Inspected commit:

```text
9ef96c0b2e3cdc72579d79216045d32805200ba0
```

[View the existing administration crate at the inspected commit](https://github.com/Benwellonedge28/Vimbai/tree/9ef96c0b2e3cdc72579d79216045d32805200ba0/rust/crates/platform/admin)

I retrieved the complete administration source in four successive ranges, extracted its public functions, internal functions, documented behaviour and test names, and retrieved the complete seed catalogue.

### 4\. Existing directory structure

```text
rust/crates/platform/admin/
├── Cargo.toml
└── src/
    ├── admin.rs
    ├── lib.rs
    └── seeds.json
```

| Existing file  | Size         |
| -------------- | ------------ |
| Cargo.toml     | 337 bytes    |
| src/admin.rs   | 59,267 bytes |
| src/lib.rs     | 407 bytes    |
| src/seeds.json | 13,971 bytes |

### 5\. Existing package

```toml
[package]
name = "vimbai_service_admin"
version = "0.1.0"
edition = "2021"
description = "Feature flags, rollout schedules, configuration, feature requests and the audit trail"
license = "MIT"

[dependencies]
serde_json = { workspace = true }
vimbai_common = { path = "../../common" }
vimbai_store = { path = "../../adapters/database" }
```

The existing package name and licence shall be preserved unless separately authorised changes are required.

### 6\. Existing library entry point

The existing `lib.rs` establishes:

```rust
#![forbid(unsafe_code)]

pub mod admin;
```

The expanded crate shall preserve the existing public administration interface through a controlled compatibility layer.

There shall not be a permanently separate V2 administration engine.

### 7\. Existing persistent record kinds

The actual implementation defines six administrative record kinds.

| Constant         | Record kind           | Relationship          |
| ---------------- | --------------------- | --------------------- |
| FEATURE_OVERRIDE | AdminFeatureOverride  | OWNS_FEATURE_OVERRIDE |
| ORG_FEATURE      | AdminOrgFeatureConfig | OWNS_ORG_FEATURE      |
| SCHEDULE         | AdminRolloutSchedule  | OWNS_ROLLOUT_SCHEDULE |
| REQUEST          | AdminFeatureRequest   | OWNS_FEATURE_REQUEST  |
| CONFIG_OVERRIDE  | AdminConfigOverride   | OWNS_CONFIG_OVERRIDE  |
| AUDIT            | AdminAuditEntry       | OWNS_ADMIN_AUDIT      |

These records shall be reconciled with the expanded administrative data model.

Existing records must not be silently discarded, reassigned to another tenant or duplicated into competing authoritative stores.

### 8\. Existing public functions

| Existing function       | Target responsibility              |
| ----------------------- | ---------------------------------- |
| features()              | Feature catalogue query            |
| feature()               | Individual feature query           |
| categories()            | Feature category projection        |
| update_feature()        | Scoped feature update              |
| set_feature_state()     | Feature activation or deactivation |
| organization_features() | Organisation feature projection    |
| set_org_feature()       | Organisation feature configuration |
| dependencies()          | Feature dependency evaluation      |
| schedules()             | Rollout schedule query             |
| schedule()              | Rollout scheduling                 |
| cancel_schedule()       | Rollout cancellation               |
| submit_request()        | Feature request submission         |
| requests()              | Feature request listing            |
| request()               | Individual feature request query   |
| review_request()        | Feature request review             |
| withdraw_request()      | Feature request withdrawal         |
| config()                | Configuration listing              |
| config_entry()          | Configuration query                |
| set_config()            | Configuration update               |
| record()                | Administrative history recording   |
| create_audit()          | Administrative audit submission    |
| audit()                 | Administrative history query       |
| services_health()       | Service-health projection          |
| stats()                 | Scoped administrative statistics   |

Every existing public function shall receive a migration and compatibility contract.

### 9\. Existing feature catalogue

The complete `seeds.json` contains the following 28 features.

| Category        | Existing feature identifiers                                                                           |
| --------------- | ------------------------------------------------------------------------------------------------------ |
| Accounting      | double_entry, single_entry, fund_accounting, project_accounting, npo_accounting, depreciation_tracking |
| Finance         | budgeting, scenario_modeling, forecasting                                                              |
| Banking         | bank_integration, pos_integration                                                                      |
| Fraud detection | fraud_detection, fraud_alerts                                                                          |
| Reporting       | custom_reports, pdf_export, excel_export, financial_statements                                         |
| Workflow        | approval_workflows, audit_trail                                                                        |
| Multimodal      | ocr_processing, voice_input                                                                            |
| Security        | oauth_login, mfa, rate_limiting                                                                        |
| System          | offline_mode, graphql_api, websocket_alerts, multi_currency                                            |

The presence of a feature in this catalogue does not prove that its underlying implementation is complete or production-ready.

The expanded registry shall distinguish declared features from verified executable capabilities.

### 10\. Existing dependency rules

| Feature            | Dependencies                  | Required permission | Minimum rollout |
| ------------------ | ----------------------------- | ------------------- | --------------- |
| Forecasting        | Budgeting, scenario modelling | finance.forecasting | 50%             |
| Voice input        | OCR processing                | multimodal.voice    | 25%             |
| Approval workflows | Audit trail                   | workflow.approval   | 10%             |

These are existing seed values, not automatically approved future requirements.

For example, voice input should not necessarily depend on OCR unless the multimodal component establishes that technical dependency.

Mandatory audit and approval requirements must not depend on optional rollout percentages.

### 11\. Existing configuration catalogue

| Existing key            | Existing default   | Future authoritative owner                  |
| ----------------------- | ------------------ | ------------------------------------------- |
| company_name            | Vimbai Corporation | Tenancy or Book profile                     |
| fiscal_year_start       | January            | Accounting or Book configuration            |
| base_currency           | USD                | Accounting and Book configuration           |
| date_format             | YYYY-MM-DD         | Shared localisation or preferences          |
| timezone                | UTC                | Applicable deployment or Book configuration |
| session_timeout_minutes | 60                 | Security and platform identity              |
| max_login_attempts      | 5                  | Security                                    |
| maintenance_mode        | False              | Administration and runtime                  |

Admin may expose and coordinate changes to these settings, but must not independently own settings whose semantics belong to another crate.

### 12\. Existing service-health catalogue

The seed file contains nine predefined service-health entries:

```text
accounting-service
finance-service
calculation-api
audit-service
api-gateway
alerts-service
notifications-service
message-bus-service
automation-engine
```

All nine are seeded with `healthy` status and version `1.0.0`, together with fixed timestamps and localhost endpoints.

These values are catalogue data, not verified live health observations.

They shall be replaced by projections of authoritative runtime evidence.

### 13\. Existing test coverage

The existing source includes tests for:

* Caller-specific feature overrides.

* Field-specific configuration merging.

* Feature listing filters.

* Preservation of the original organisation activation timestamp.

* Dependency satisfaction.

* Rollout scheduling and cancellation.

* Feature request submission and review.

* Sensitive configuration masking.

* Caller-stated administrative audit actors.

* Caller-scoped statistics.

These tests shall be preserved where their expected behaviour is correct.

Tests that explicitly preserve unsafe trust assumptions shall be corrected.

### 14\. Critical findings and required corrections

| Finding                                             | Required correction                                                           | Priority |
| --------------------------------------------------- | ----------------------------------------------------------------------------- | -------- |
| Caller-stated audit actor                           | Bind audit records to authenticated principal evidence                        | Critical |
| Caller-stated feature requester                     | Distinguish authenticated submitter from represented requester                | High     |
| Mandatory protections represented as ordinary flags | Prevent disabling mandatory safeguards                                        | Critical |
| Seeded healthy service states                       | Require actual health observations                                            | High     |
| Compiled feature catalogue                          | Versioned, validated capability registration                                  | High     |
| Fixed dependency catalogue                          | Validated extensible dependency graph                                         | High     |
| Sensitive configuration reveal option               | Security-authorised access or opaque secret references                        | Critical |
| Accounting settings stored in admin catalogue       | Delegate authoritative validation to accounting and Books                     | High     |
| Security settings stored in admin catalogue         | Delegate authoritative validation to security                                 | High     |
| Caller and organisation scope model                 | Establish explicit administrative authority boundaries                        | High     |
| Legacy audit records                                | Preserve historical provenance without treating unverified actors as verified | High     |

The reachability of these behaviours through the gateway and runtime still requires consumer-level verification.

### PART III — ARCHITECTURAL OWNERSHIP

### 15\. Administrative control plane

### Vimbai Administration

Administrative configuration, changes and operational coordination

Deployment administration

Feature management

Capability management

Configuration management

Rollout management

Release coordination

Maintenance coordination

Administrative requests

Resource configuration

Change management

Extension administration

Administrative history

Application orchestration and authoritative contracts

Identity

Security

Access-control

Tenancy

Books

Monetisation

Workflow

Runtime

Audit

Documents

Database

Ledger-core

### 16\. Authoritative responsibility matrix

| Capability                     | Authoritative owner      | Admin responsibility                         |
| ------------------------------ | ------------------------ | -------------------------------------------- |
| Administrative feature flags   | Admin                    | Own lifecycle and resolution                 |
| Rollout plans                  | Admin                    | Own plans and administrative state           |
| Administrative configuration   | Admin                    | Own administrative settings                  |
| Feature requests               | Admin                    | Own submission and review records            |
| Administrative change sets     | Admin                    | Own change intent and history                |
| Authentication                 | Platform identity        | Consume authenticated actor evidence         |
| Economic identity              | Domain identity          | Reference authorised economic subjects       |
| Roles and permissions          | RBAC and ABAC            | Coordinate authorised changes                |
| Security policies              | Security                 | Reference and coordinate changes             |
| Security approvals             | Security and workflow    | Bind applicable approval requirements        |
| Organisation membership        | Tenancy                  | Coordinate authorised operations             |
| Book ownership and lifecycle   | Books                    | Coordinate authorised operations             |
| Encrypted Book containers      | Books                    | Reference protected operations               |
| Financial postings             | Ledger-core              | No posting implementation                    |
| Ledger services                | Ledger-services          | Reference supported operations               |
| Accounting policies            | Accounting               | Delegate policy validation                   |
| Financial statements           | Accounting and reporting | Expose applicable feature availability       |
| Subscriptions and entitlements | Monetisation             | Consume entitlement decisions                |
| Document processing            | Documents                | Coordinate administrative access             |
| OCR and multimodal processing  | Multimodal               | Configure applicable capability availability |
| Intelligence                   | Intelligence component   | Manage administrative availability only      |
| Workflow execution             | Workflow                 | Submit administrative workflows              |
| Automation execution           | Automation and runtime   | Submit authorised operations                 |
| Runtime health                 | Runtime                  | Project actual observations                  |
| Resource enforcement           | Runtime and security     | Configure approved resource policies         |
| Synchronisation                | Offline-sync             | Bind administrative state replication        |
| Independent audit              | Audit                    | Supply administrative evidence               |
| Event delivery                 | Platform events          | Publish administrative event semantics       |
| Persistence                    | Database adapters        | Define administrative storage requirements   |
| Cross-component execution      | Application              | Coordinate through authoritative interfaces  |

### 17\. Administrative scopes

Deployment

Independent installation and deployment configuration

Organisation

Authorised institutional administration

Book

Applicable Book configuration and capabilities

User

Permitted personal preferences

Device

Applicable device-local configuration

Scopes represent administrative boundaries, not automatic permission inheritance.

Deployment administrators must not automatically gain access to organisation financial records.

Organisation administrators must not automatically gain access to independently encrypted Books.

A user preference must not override mandatory deployment, security or financial requirements.

### PART IV — COMPLETE EXPANDED DIRECTORY STRUCTURE

### 18\. Target root architecture

```text
rust/crates/platform/admin/
├── AGENTS.md
├── Cargo.toml
├── README.md
├── ADMIN-DESIGN.md
├── ADMIN-CONTRACT.md
├── CHANGELOG.md
│
├── src/
│   ├── lib.rs
│   ├── admin.rs
│   ├── seeds.json
│   │
│   ├── foundation/
│   ├── contracts/
│   ├── administration/
│   ├── administrative_scopes/
│   ├── deployment/
│   ├── organisations/
│   ├── books/
│   ├── users/
│   ├── capabilities/
│   ├── features/
│   ├── dependencies/
│   ├── configuration/
│   ├── configuration_inheritance/
│   ├── overrides/
│   ├── rollout/
│   ├── releases/
│   ├── services/
│   ├── maintenance/
│   ├── extensions/
│   ├── resources/
│   ├── quotas/
│   ├── administrative_requests/
│   ├── feature_requests/
│   ├── change_management/
│   ├── administrative_operations/
│   ├── bulk_administration/
│   ├── scheduling/
│   ├── health/
│   ├── diagnostics/
│   ├── administrative_history/
│   ├── persistence/
│   ├── concurrency/
│   ├── integration/
│   ├── events/
│   ├── offline_administration/
│   ├── recovery/
│   ├── migration/
│   ├── compatibility/
│   └── errors/
│
├── catalog/
├── contracts/
├── specifications/
├── docs/
├── tests/
├── benches/
├── fixtures/
└── examples/
```

All newly proposed paths are target architecture. They are not claims that those files already exist.

The final approved structure shall consolidate overlapping modules wherever an existing authoritative implementation can be reused.

### 19\. Existing file preservation

```text
src/lib.rs
src/admin.rs
src/seeds.json
```

| File       | Required future treatment                           |
| ---------- | --------------------------------------------------- |
| lib.rs     | Public interfaces and crate-level safety            |
| admin.rs   | Compatibility facade delegating to expanded modules |
| seeds.json | Versioned legacy catalogue and migration source     |

The expanded implementation shall progressively extract responsibilities from `admin.rs`.

It shall not maintain two independent implementations of feature management, configuration, rollout or administrative history.

### PART V — ADMINISTRATIVE FOUNDATION

### 20\. Foundation module

```text
src/foundation/
├── mod.rs
├── administrative_id.rs
├── deployment_reference.rs
├── organisation_reference.rs
├── book_reference.rs
├── principal_reference.rs
├── feature_id.rs
├── capability_id.rs
├── configuration_key.rs
├── change_id.rs
├── rollout_id.rs
├── request_id.rs
├── revision.rs
├── validity.rs
├── effective_time.rs
├── administrative_context.rs
├── administrative_status.rs
├── invariants.rs
└── validation.rs
```

The foundation shall define administration-specific primitives.

Shared identifiers, time representations, monetary types, serialization, hashing and general validation shall reuse existing authoritative components.

The foundation must not become another `vimbai_common`.

### 21\. Administrative contracts

```text
src/contracts/
├── mod.rs
├── administration_contract.rs
├── scope_contract.rs
├── feature_contract.rs
├── capability_contract.rs
├── configuration_contract.rs
├── rollout_contract.rs
├── change_contract.rs
├── request_contract.rs
├── maintenance_contract.rs
├── resource_contract.rs
├── health_contract.rs
├── history_contract.rs
├── persistence_contract.rs
├── execution_contract.rs
├── compatibility_contract.rs
└── integration_contract.rs
```

Contracts shall establish:

* Authoritative inputs and outputs.

* Scope and ownership requirements.

* Administrative operation semantics.

* State transitions.

* Transaction boundaries.

* Failure and recovery requirements.

* Integration responsibilities.

* Compatibility guarantees.

These contracts shall not duplicate existing security, tenancy, application or database contracts.

### 22\. Administration engine

```text
src/administration/
├── mod.rs
├── administrative_operation.rs
├── operation_descriptor.rs
├── operation_registry.rs
├── operation_context.rs
├── operation_request.rs
├── operation_result.rs
├── operation_resolution.rs
├── administrative_authority_reference.rs
│
├── validation/
│   ├── mod.rs
│   ├── request_validation.rs
│   ├── scope_validation.rs
│   ├── revision_validation.rs
│   ├── capability_validation.rs
│   └── dependency_validation.rs
│
├── execution/
│   ├── mod.rs
│   ├── execution_request.rs
│   ├── execution_plan.rs
│   ├── execution_binding.rs
│   ├── execution_result.rs
│   └── execution_verification.rs
│
└── outcomes/
    ├── mod.rs
    ├── completed.rs
    ├── rejected.rs
    ├── pending.rs
    ├── deferred.rs
    ├── partially_completed.rs
    └── indeterminate.rs
```

The administration engine shall coordinate administrative intent and administrative state.

Application and runtime infrastructure shall remain responsible for cross-component execution.

### PART VI — ADMINISTRATIVE SCOPES AND AUTHORITY

### 23\. Administrative scopes

```text
src/administrative_scopes/
├── mod.rs
├── scope.rs
├── scope_type.rs
├── scope_reference.rs
├── scope_registry.rs
├── scope_context.rs
├── scope_resolution.rs
├── scope_relationship.rs
├── scope_validation.rs
│
├── deployment/
│   ├── mod.rs
│   ├── deployment_scope.rs
│   └── deployment_binding.rs
│
├── organisation/
│   ├── mod.rs
│   ├── organisation_scope.rs
│   └── tenancy_binding.rs
│
├── book/
│   ├── mod.rs
│   ├── book_scope.rs
│   └── book_binding.rs
│
├── user/
│   ├── mod.rs
│   ├── user_scope.rs
│   └── principal_binding.rs
│
└── device/
    ├── mod.rs
    ├── device_scope.rs
    └── device_binding.rs
```

Administrative scopes shall reference authoritative identities and relationships.

Admin shall not maintain a competing organisation hierarchy, Book membership registry or user account registry.

### 24\. Administrative authority

Administrative authority shall be evaluated through existing access-control and security mechanisms.

| Administrative responsibility | Example permitted operation              |
| ----------------------------- | ---------------------------------------- |
| Deployment administration     | Configure installation capabilities      |
| Organisation administration   | Manage authorised organisation settings  |
| Book administration           | Configure applicable Book features       |
| Feature administration        | Manage optional feature availability     |
| Release administration        | Authorise an approved rollout            |
| Configuration administration  | Change permitted administrative settings |
| Maintenance administration    | Schedule maintenance                     |
| Resource administration       | Configure approved resource allocations  |
| Request review                | Review feature requests                  |
| Administrative audit          | Inspect authorised change history        |

These are administrative responsibility categories, not hardcoded RBAC roles.

Actual role definitions and assignments shall remain with RBAC.

### 25\. Administrative authority limitations

No administrative authority shall inherently grant:

* Access to every Book.

* Access to every financial record.

* Access to every organisation.

* Possession of encryption keys.

* Permission to impersonate users.

* Permission to override mandatory security.

* Permission to rewrite ledger history.

* Permission to bypass commercial entitlements.

Emergency administrative access, where supported, must follow the existing security contract and retain authoritative evidence.

### PART VII — DEPLOYMENT ADMINISTRATION

### 26\. Deployment architecture

```text
src/deployment/
├── mod.rs
├── deployment.rs
├── deployment_descriptor.rs
├── deployment_registry.rs
├── deployment_configuration.rs
├── deployment_capabilities.rs
├── deployment_status.rs
├── deployment_revision.rs
│
├── lifecycle/
│   ├── mod.rs
│   ├── registration.rs
│   ├── initialization.rs
│   ├── activation.rs
│   ├── restriction.rs
│   ├── suspension.rs
│   ├── reactivation.rs
│   └── retirement.rs
│
├── profiles/
│   ├── mod.rs
│   ├── deployment_profile.rs
│   ├── profile_registry.rs
│   ├── local_profile.rs
│   ├── offline_profile.rs
│   ├── self_hosted_profile.rs
│   ├── managed_profile.rs
│   └── federated_profile.rs
│
├── topology/
│   ├── mod.rs
│   ├── topology_reference.rs
│   ├── node_reference.rs
│   ├── service_reference.rs
│   └── topology_projection.rs
│
└── integration/
    ├── mod.rs
    ├── runtime_binding.rs
    ├── configuration_binding.rs
    ├── lifecycle_binding.rs
    └── authority_binding.rs
```

### 27\. Supported deployment environments

| Environment                | Administrative model                       |
| -------------------------- | ------------------------------------------ |
| Offline mobile             | Device-local administrative authority      |
| Personal computer          | Independent local administration           |
| Household installation     | Applicable household administrative scopes |
| Community deployment       | Authorised community administration        |
| Small business             | Local or hosted administration             |
| Enterprise                 | Delegated institutional administration     |
| Government                 | Independent sovereign administration       |
| International organisation | Distributed institutional administration   |
| Self-hosted infrastructure | Installation-controlled administration     |
| Managed cloud              | Contractually scoped administration        |
| Federated infrastructure   | Independent cooperating authorities        |

The deployment profiles shall be declarative where practical. They must not introduce a separate administration engine for every environment.

A self-hosted deployment shall not depend on a central Vimbai administrative server for ordinary local administration.

### PART VIII — ORGANISATION, BOOK AND USER ADMINISTRATION

### 28\. Organisation administration

```text
src/organisations/
├── mod.rs
├── organisation_reference.rs
├── organisation_admin_context.rs
├── organisation_admin_projection.rs
├── organisation_configuration.rs
├── organisation_feature_configuration.rs
├── organisation_capability_projection.rs
├── organisation_change_request.rs
├── organisation_maintenance_request.rs
├── organisation_resource_request.rs
├── organisation_status_binding.rs
└── tenancy_binding.rs
```

The existing `organization_features()` and `set_org_feature()` operations shall migrate into this architecture.

Tenancy remains authoritative for organisation creation, membership, ownership and isolation.

Admin shall not establish an alternative organisation access route.

### 29\. Book administration

```text
src/books/
├── mod.rs
├── book_reference.rs
├── book_admin_context.rs
├── book_admin_projection.rs
├── book_configuration_binding.rs
├── book_feature_configuration.rs
├── book_capability_projection.rs
├── book_change_request.rs
├── book_maintenance_request.rs
├── book_resource_request.rs
├── book_lifecycle_binding.rs
├── book_entitlement_binding.rs
└── book_security_binding.rs
```

Book administration shall use the proposed universal Books infrastructure.

It must not implement another Book registry, Book lifecycle, Book container or ownership engine.

### Universal Book support

The same administration architecture shall accommodate:

| Book family                | Administrative applicability                             |
| -------------------------- | -------------------------------------------------------- |
| Personal                   | Individual settings and available features               |
| Household and family       | Shared configuration and authorised management           |
| Community                  | Member-facing and institutional settings                 |
| Sole trader                | Business configuration                                   |
| Partnership                | Applicable partnership administration                    |
| Company                    | Institutional configuration and delegated administration |
| Cooperative                | Authorised member and institutional administration       |
| Nonprofit and charity      | Applicable organisational capabilities                   |
| Foundation and trust       | Governed administrative operations                       |
| Estate                     | Authorised representative administration                 |
| Government                 | Institutional and sovereign administration               |
| International organisation | Federated administrative scopes                          |
| Custom Book                | Registered capabilities and configuration schemas        |

Adding a new Book type shall not require rewriting Admin.

### 30\. User administration

```text
src/users/
├── mod.rs
├── principal_reference.rs
├── user_admin_context.rs
├── user_admin_projection.rs
├── user_preferences_binding.rs
├── user_feature_override.rs
├── user_configuration_override.rs
├── user_administrative_request.rs
├── account_management_binding.rs
└── identity_binding.rs
```

Existing caller-owned feature and configuration overrides shall be preserved where appropriate.

User administration must not duplicate:

* Account registration.

* Password management.

* Authentication.

* MFA.

* Session management.

* Account recovery.

* Role assignments.

Those operations shall delegate to their authoritative components.

### PART IX — UNIVERSAL CAPABILITY REGISTRY

### 31\. Capability architecture

```text
src/capabilities/
├── mod.rs
├── capability.rs
├── capability_descriptor.rs
├── capability_reference.rs
├── capability_registry.rs
├── capability_namespace.rs
├── capability_version.rs
├── capability_category.rs
├── capability_status.rs
├── capability_owner.rs
│
├── registration/
│   ├── mod.rs
│   ├── registration_request.rs
│   ├── descriptor_validation.rs
│   ├── owner_validation.rs
│   ├── compatibility_validation.rs
│   └── registration_result.rs
│
├── discovery/
│   ├── mod.rs
│   ├── service_catalogue_binding.rs
│   ├── runtime_capability_binding.rs
│   ├── installed_capabilities.rs
│   └── capability_inventory.rs
│
├── classification/
│   ├── mod.rs
│   ├── mandatory_capability.rs
│   ├── optional_capability.rs
│   ├── experimental_capability.rs
│   ├── external_capability.rs
│   └── capability_classification.rs
│
└── resolution/
    ├── mod.rs
    ├── implementation_availability.rs
    ├── deployment_availability.rs
    ├── book_applicability.rs
    ├── entitlement_binding.rs
    ├── permission_binding.rs
    ├── security_binding.rs
    └── effective_availability.rs
```

### 32\. Capability descriptors

An administrative capability descriptor should contain:

```text
CapabilityDescriptor
├── Stable identifier
├── Namespace
├── Authoritative component
├── Supported contract version
├── Implementation availability reference
├── Administrative classification
├── Applicable scopes
├── Configuration schema reference
├── Dependency references
├── Compatibility requirements
├── Applicable entitlement reference
├── Applicable permission reference
├── Resource requirement reference
└── Lifecycle status
```

This is a proposed semantic model, not an existing Rust type.

The registry shall consume Vimbai's authoritative service catalogue rather than create a competing service inventory.

### 33\. Capability availability resolution

Implementation

Is the capability actually implemented and installed?

Deployment

Is it supported in this installation?

Book applicability

Does it apply to this Book?

Administrative configuration

Has it been enabled where optional?

Dependencies

Are required capabilities available?

Entitlement

Does the applicable subscription permit it?

Authorisation

Does the actor have permission?

Security

Are mandatory protective requirements satisfied?

Resources

Can the runtime safely execute it?

Effective capability availability

This is a logical composition of requirements, not a replacement for application enforcement.

A capability appearing in an administrative interface does not establish authorisation to execute it.

### PART X — FEATURE MANAGEMENT

### 34\. Feature architecture

```text
src/features/
├── mod.rs
├── feature.rs
├── feature_definition.rs
├── feature_reference.rs
├── feature_registry.rs
├── feature_category.rs
├── feature_version.rs
├── feature_status.rs
├── feature_classification.rs
├── feature_configuration.rs
│
├── lifecycle/
│   ├── mod.rs
│   ├── experimental.rs
│   ├── preview.rs
│   ├── beta.rs
│   ├── stable.rs
│   ├── deprecated.rs
│   └── retired.rs
│
├── activation/
│   ├── mod.rs
│   ├── activation_request.rs
│   ├── activation_validation.rs
│   ├── activation_result.rs
│   ├── enable.rs
│   ├── disable.rs
│   └── restriction.rs
│
├── queries/
│   ├── mod.rs
│   ├── feature_lookup.rs
│   ├── feature_listing.rs
│   ├── category_listing.rs
│   ├── feature_filter.rs
│   └── feature_projection.rs
│
└── resolution/
    ├── mod.rs
    ├── default_state.rs
    ├── effective_state.rs
    ├── scope_resolution.rs
    ├── dependency_resolution.rs
    ├── rollout_resolution.rs
    └── availability.rs
```

### 35\. Separate feature dimensions

The existing implementation uses four statuses:

```text
enabled
disabled
beta
deprecated
```

These combine different concepts.

The expanded model shall distinguish:

| Dimension                 | Illustrative values                         |
| ------------------------- | ------------------------------------------- |
| Development maturity      | Experimental, preview, beta, stable         |
| Administrative activation | Enabled, disabled, restricted               |
| Lifecycle                 | Active, deprecated, retired                 |
| Installation availability | Installed, unavailable, unsupported         |
| Dependency resolution     | Satisfied, unsatisfied, indeterminate       |
| Commercial entitlement    | Applicable authoritative entitlement result |
| Security availability     | Applicable authoritative security result    |

A beta feature may be administratively enabled without becoming a stable production capability.

Legacy statuses shall be mapped through a documented compatibility policy.

### 36\. Mandatory and optional features

| Existing feature   | Required administrative treatment                                              |
| ------------------ | ------------------------------------------------------------------------------ |
| double_entry       | Optional interface availability must never disable mandatory ledger balancing  |
| single_entry       | Incomplete-record workflows must not weaken authoritative ledger invariants    |
| audit_trail        | Mandatory audit evidence cannot be disabled                                    |
| mfa                | Required MFA cannot be disabled by a feature override                          |
| rate_limiting      | Mandatory protective resource restrictions remain enforced                     |
| approval_workflows | Mandatory approvals remain enforced                                            |
| offline_mode       | Administrative configuration cannot corrupt offline data or pending operations |
| multi_currency     | Disabling optional interfaces cannot invalidate existing monetary records      |
| budgeting          | Optional availability remains subject to Book entitlement                      |
| forecasting        | Availability depends on verified implementation and applicable requirements    |
| ocr_processing     | Optional capability controlled through administrative availability             |

Admin may configure optional functionality, but it must not classify foundational correctness requirements as optional protections.

### PART XI — FEATURE DEPENDENCIES

### 37\. Dependency architecture

```text
src/dependencies/
├── mod.rs
├── dependency.rs
├── dependency_reference.rs
├── dependency_type.rs
├── dependency_registry.rs
├── dependency_graph.rs
├── dependency_constraint.rs
│
├── validation/
│   ├── mod.rs
│   ├── missing_dependency.rs
│   ├── cycle_detection.rs
│   ├── version_validation.rs
│   ├── scope_validation.rs
│   └── compatibility_validation.rs
│
├── resolution/
│   ├── mod.rs
│   ├── direct_dependencies.rs
│   ├── transitive_dependencies.rs
│   ├── dependency_order.rs
│   ├── dependency_satisfaction.rs
│   └── dependency_result.rs
│
└── impact/
    ├── mod.rs
    ├── dependent_capabilities.rs
    ├── activation_impact.rs
    ├── deactivation_impact.rs
    └── change_impact.rs
```

The existing three dependency rules shall become migration inputs.

The expanded implementation shall support:

* Direct and transitive dependencies.

* Required and optional dependencies.

* Version compatibility.

* Scope compatibility.

* Dependency cycle rejection.

* Deactivation impact assessment.

* Explicit unsupported or indeterminate results.

A dependency graph shall not independently grant access to a dependent feature.

### PART XII — CONFIGURATION MANAGEMENT

### 38\. Configuration architecture

```text
src/configuration/
├── mod.rs
├── configuration.rs
├── configuration_descriptor.rs
├── configuration_registry.rs
├── configuration_schema.rs
├── configuration_value.rs
├── configuration_type.rs
├── configuration_revision.rs
├── configuration_owner.rs
├── configuration_classification.rs
│
├── registration/
│   ├── mod.rs
│   ├── descriptor_registration.rs
│   ├── schema_registration.rs
│   ├── owner_validation.rs
│   └── registration_result.rs
│
├── validation/
│   ├── mod.rs
│   ├── type_validation.rs
│   ├── schema_validation.rs
│   ├── constraint_validation.rs
│   ├── owner_validation_binding.rs
│   └── compatibility_validation.rs
│
├── lifecycle/
│   ├── mod.rs
│   ├── draft.rs
│   ├── proposed.rs
│   ├── validated.rs
│   ├── activation.rs
│   ├── replacement.rs
│   ├── rollback.rs
│   └── retirement.rs
│
├── queries/
│   ├── mod.rs
│   ├── configuration_lookup.rs
│   ├── configuration_listing.rs
│   ├── configuration_history.rs
│   └── configuration_projection.rs
│
└── sensitive/
    ├── mod.rs
    ├── sensitive_classification.rs
    ├── secret_reference.rs
    ├── masked_projection.rs
    ├── disclosure_binding.rs
    └── redaction_binding.rs
```

### 39\. Configuration ownership

Admin shall distinguish three categories.

| Category                     | Example                       | Ownership           |
| ---------------------------- | ----------------------------- | ------------------- |
| Administrative configuration | Optional feature availability | Admin               |
| Delegated configuration      | Accounting fiscal calendar    | Accounting or Books |
| Protected configuration      | Session security requirements | Security            |

Admin may present a unified configuration interface, but every delegated configuration change must be validated and executed by its authoritative owner.

A general `set_config()` operation must not become a mechanism for bypassing domain-specific validation.

### 40\. Configuration data types

The configuration registry shall support applicable typed values:

```text
Boolean
Integer
Exact decimal
Text
Identifier reference
Enumeration
Duration
Timestamp
Date
Collection
Structured object
Secret reference
Version reference
```

These are semantic categories.

Shared types shall be reused rather than independently reimplemented.

Financial values shall use authoritative Vimbai monetary and exact arithmetic types where applicable.

### 41\. Sensitive configuration

The existing implementation masks sensitive configuration values and supports explicit disclosure requests.

The expanded implementation shall ensure:

* Sensitive classification is authoritative.

* Ordinary configuration queries return masked values or secret references.

* Disclosure requests do not independently establish permission.

* Secret storage is delegated to approved infrastructure.

* Administrative history never contains plaintext secrets.

* Secret rotation uses authoritative security and credential mechanisms.

* Exported administrative configurations do not expose protected credentials.

Admin shall not implement another key vault, encryption engine or credential store.

### PART XIII — CONFIGURATION INHERITANCE AND OVERRIDES

### 42\. Configuration inheritance

```text
src/configuration_inheritance/
├── mod.rs
├── inheritance_rule.rs
├── inheritance_profile.rs
├── inheritance_registry.rs
├── precedence.rs
├── scope_chain.rs
├── inheritance_resolution.rs
├── effective_configuration.rs
├── configuration_provenance.rs
├── non_overridable_constraint.rs
├── conflict_resolution.rs
└── validation.rs
```

Configuration inheritance shall be declared per configuration key.

Not every configuration key shall be inheritable across every scope.

### Illustrative configuration inheritance

Explore a hypothetical optional feature. This is not connected to Vimbai.

Deployment

Enabled

Organisation

Inherit

Book

Inherit

Mandatory safeguard — cannot be disabled

Evaluate scope

DeploymentOrganisationBook

Resolved administrative state

### Enabled

This example permits lower-scope overrides. Actual inheritance rules must be declared by the configuration owner.

### 43\. Override architecture

```text
src/overrides/
├── mod.rs
├── override_record.rs
├── override_type.rs
├── override_scope.rs
├── override_revision.rs
├── override_validity.rs
├── override_validation.rs
│
├── feature/
│   ├── mod.rs
│   ├── feature_override.rs
│   ├── feature_override_merge.rs
│   └── feature_override_resolution.rs
│
├── configuration/
│   ├── mod.rs
│   ├── configuration_override.rs
│   ├── configuration_override_merge.rs
│   └── configuration_override_resolution.rs
│
└── lifecycle/
    ├── mod.rs
    ├── creation.rs
    ├── replacement.rs
    ├── expiration.rs
    ├── removal.rs
    └── historical_resolution.rs
```

The existing field-specific merging behaviour shall be preserved.

Updating one configuration field must not unintentionally overwrite unrelated fields.

An absent override, an explicit null value and removal of an override must have distinct semantics.

### PART XIV — ROLLOUT MANAGEMENT

### 44\. Rollout architecture

```text
src/rollout/
├── mod.rs
├── rollout.rs
├── rollout_plan.rs
├── rollout_stage.rs
├── rollout_strategy.rs
├── rollout_schedule.rs
├── rollout_status.rs
├── rollout_revision.rs
│
├── strategies/
│   ├── mod.rs
│   ├── percentage.rs
│   ├── cohort.rs
│   ├── organisation.rs
│   ├── deployment.rs
│   ├── staged.rs
│   └── targeted.rs
│
├── assignment/
│   ├── mod.rs
│   ├── assignment_context.rs
│   ├── assignment_key.rs
│   ├── deterministic_assignment.rs
│   ├── eligibility.rs
│   └── assignment_result.rs
│
├── execution/
│   ├── mod.rs
│   ├── scheduling.rs
│   ├── activation.rs
│   ├── progression.rs
│   ├── pause.rs
│   ├── resume.rs
│   ├── cancellation.rs
│   ├── completion.rs
│   └── rollback.rs
│
└── verification/
    ├── mod.rs
    ├── readiness_binding.rs
    ├── dependency_validation.rs
    ├── health_binding.rs
    ├── compatibility_validation.rs
    └── rollout_result.rs
```

### 45\. Rollout lifecycle

Illustrative rollout lifecycle. Applicable approval requirements come from security and workflow.

### 46\. Deterministic rollout assignment

Percentage rollouts shall not randomly change eligibility on every request.

Assignment shall be reproducible for the same:

* Feature identifier.

* Rollout revision.

* Stable eligible subject or scope.

* Assignment profile.

* Applicable configuration revision.

The assignment mechanism shall reuse approved hashing primitives.

It must not require collecting unrelated personal information.

### 47\. Rollout safeguards

A rollout shall not:

* Disable mandatory financial validation.

* Disable required security controls.

* Invalidate previously committed records.

* Silently migrate incompatible Book formats.

* Remove the ability to inspect historical records.

* Expand permissions beyond authoritative access-control decisions.

The existing cancellation-by-feature behaviour shall be retained only when the targeted rollout is unambiguous.

Where multiple rollout plans exist for one feature, an explicit plan identifier or authorised bulk cancellation shall be required.

### PART XV — RELEASE ADMINISTRATION

### 48\. Release coordination

```text
src/releases/
├── mod.rs
├── release_reference.rs
├── release_descriptor.rs
├── release_registry_binding.rs
├── release_channel.rs
├── release_status.rs
├── release_eligibility.rs
│
├── compatibility/
│   ├── mod.rs
│   ├── component_compatibility.rs
│   ├── schema_compatibility.rs
│   ├── configuration_compatibility.rs
│   └── deployment_compatibility.rs
│
├── planning/
│   ├── mod.rs
│   ├── release_plan.rs
│   ├── upgrade_request.rs
│   ├── readiness_binding.rs
│   └── rollback_plan_binding.rs
│
└── execution/
    ├── mod.rs
    ├── deployment_request.rs
    ├── deployment_result.rs
    ├── verification_binding.rs
    └── reconciliation.rs
```

Admin shall coordinate release eligibility and administrative release decisions.

It shall not become a competing build system, package manager, deployment agent or software updater.

Actual binary verification, installation and runtime execution must remain with approved infrastructure.

A release rollback shall not automatically reverse irreversible database migrations or committed financial transactions.

### PART XVI — SERVICE ADMINISTRATION

### 49\. Service architecture

```text
src/services/
├── mod.rs
├── service_reference.rs
├── service_descriptor_binding.rs
├── service_catalogue_binding.rs
├── service_admin_context.rs
├── service_configuration.rs
├── service_availability.rs
├── service_dependency_projection.rs
│
├── operations/
│   ├── mod.rs
│   ├── activation_request.rs
│   ├── restriction_request.rs
│   ├── restart_request.rs
│   ├── shutdown_request.rs
│   └── operation_result.rs
│
└── integration/
    ├── mod.rs
    ├── runtime_binding.rs
    ├── health_binding.rs
    ├── maintenance_binding.rs
    └── configuration_binding.rs
```

Service administration shall reuse the existing service catalogue and runtime contracts.

A modular monolith deployment must not be forced to simulate independently running microservices merely because the administration interface displays service names.

Administrative operations shall reflect actual deployment capabilities.

### PART XVII — MAINTENANCE MANAGEMENT

### 50\. Maintenance architecture

```text
src/maintenance/
├── mod.rs
├── maintenance_request.rs
├── maintenance_plan.rs
├── maintenance_window.rs
├── maintenance_scope.rs
├── maintenance_status.rs
├── maintenance_revision.rs
│
├── planning/
│   ├── mod.rs
│   ├── impact_assessment.rs
│   ├── dependency_assessment.rs
│   ├── readiness_binding.rs
│   ├── notification_binding.rs
│   └── approval_binding.rs
│
├── execution/
│   ├── mod.rs
│   ├── activation.rs
│   ├── restriction_binding.rs
│   ├── drain_binding.rs
│   ├── progress_binding.rs
│   ├── completion.rs
│   └── cancellation.rs
│
└── recovery/
    ├── mod.rs
    ├── interrupted_maintenance.rs
    ├── verification_binding.rs
    └── reconciliation.rs
```

Maintenance shall support scoped restrictions rather than only a global Boolean switch.

| Maintenance scope | Example                                  |
| ----------------- | ---------------------------------------- |
| Deployment        | Installation upgrade                     |
| Organisation      | Organisation-specific migration          |
| Book              | Book restoration or approved maintenance |
| Component         | Accounting component upgrade             |
| Service           | Runtime service restart                  |
| Node              | Distributed node maintenance             |
| Feature           | Temporary optional feature restriction   |

A maintenance restriction must not silently discard accepted transactions or pending synchronisation operations.

### PART XVIII — EXTENSION ADMINISTRATION

### 51\. Extension architecture

```text
src/extensions/
├── mod.rs
├── extension_reference.rs
├── extension_descriptor.rs
├── extension_registry_binding.rs
├── extension_capability_binding.rs
├── extension_configuration.rs
├── extension_status.rs
│
├── lifecycle/
│   ├── mod.rs
│   ├── registration_request.rs
│   ├── activation_request.rs
│   ├── suspension_request.rs
│   ├── upgrade_request.rs
│   └── retirement_request.rs
│
└── verification/
    ├── mod.rs
    ├── compatibility_binding.rs
    ├── integrity_binding.rs
    ├── permission_binding.rs
    ├── security_binding.rs
    └── resource_binding.rs
```

Extensions may include approved integrations, optional components, document capabilities, calculation capabilities and future extension mechanisms.

Admin shall manage their administrative availability.

It must not implement arbitrary code execution, a competing plugin runtime or an unrestricted extension installation mechanism.

Registering an extension shall not automatically grant it access to financial records.

### PART XIX — RESOURCE AND QUOTA ADMINISTRATION

### 52\. Resource administration

```text
src/resources/
├── mod.rs
├── resource_reference.rs
├── resource_descriptor.rs
├── resource_configuration.rs
├── resource_scope.rs
├── resource_budget_reference.rs
├── resource_allocation_request.rs
├── resource_allocation_result.rs
│
├── categories/
│   ├── mod.rs
│   ├── compute.rs
│   ├── memory.rs
│   ├── storage.rs
│   ├── network.rs
│   ├── concurrency.rs
│   └── background_processing.rs
│
└── integration/
    ├── mod.rs
    ├── runtime_binding.rs
    ├── resource_manager_binding.rs
    ├── security_binding.rs
    └── entitlement_binding.rs
```

### 53\. Quota administration

```text
src/quotas/
├── mod.rs
├── quota_reference.rs
├── quota_descriptor.rs
├── quota_configuration.rs
├── quota_scope.rs
├── quota_revision.rs
├── quota_change_request.rs
├── quota_validation.rs
├── quota_projection.rs
├── enforcement_binding.rs
└── entitlement_binding.rs
```

Admin shall configure authorised resource budgets and quotas.

Actual measurement, allocation and enforcement shall remain with runtime, storage, security and applicable entitlement infrastructure.

A commercial storage entitlement must not be confused with a physical storage safety limit.

### 54\. Resource-aware administration

Vimbai shall support constrained devices and large distributed deployments without imposing identical operational requirements.

Examples include:

| Environment               | Administrative considerations                        |
| ------------------------- | ---------------------------------------------------- |
| Low-memory mobile device  | Lazy loading and bounded administrative queries      |
| Offline laptop            | Local configuration and deferred external operations |
| Small server              | Configurable worker and storage allocations          |
| Enterprise cluster        | Scoped resource administration                       |
| Government infrastructure | Independent deployment policies                      |
| Distributed installation  | Node-level resource and maintenance coordination     |

No arbitrary universal operational limits shall be embedded in the administration engine.

Nevertheless, validated resource limits are necessary for safe operation and protection against resource exhaustion.

### PART XX — ADMINISTRATIVE AND FEATURE REQUESTS

### 55\. Administrative requests

```text
src/administrative_requests/
├── mod.rs
├── administrative_request.rs
├── request_descriptor.rs
├── request_type.rs
├── request_registry.rs
├── request_context.rs
├── request_status.rs
├── request_revision.rs
│
├── submission/
│   ├── mod.rs
│   ├── submission_request.rs
│   ├── submitter_binding.rs
│   ├── represented_requester.rs
│   └── submission_validation.rs
│
├── review/
│   ├── mod.rs
│   ├── review_request.rs
│   ├── review_result.rs
│   ├── reviewer_binding.rs
│   └── approval_binding.rs
│
└── lifecycle/
    ├── mod.rs
    ├── pending.rs
    ├── under_review.rs
    ├── accepted.rs
    ├── rejected.rs
    ├── withdrawn.rs
    └── completed.rs
```

### 56\. Feature requests

```text
src/feature_requests/
├── mod.rs
├── feature_request.rs
├── feature_request_context.rs
├── feature_request_category.rs
├── feature_request_status.rs
├── feature_request_submission.rs
├── feature_request_review.rs
├── feature_request_withdrawal.rs
├── duplicate_request_reference.rs
├── implementation_reference.rs
├── release_reference.rs
├── request_projection.rs
└── compatibility.rs
```

The existing feature-request functionality shall be expanded rather than recreated independently.

A feature request shall distinguish:

| Field                    | Meaning                                       |
| ------------------------ | --------------------------------------------- |
| Submitted by             | Authenticated actor who submitted the request |
| Requested for            | Authorised represented person or organisation |
| Reviewed by              | Authenticated reviewing actor                 |
| Decision                 | Recorded review outcome                       |
| Implementation reference | Verified development or release reference     |
| Availability             | Actual capability availability                |

A feature request marked approved does not establish that the feature has been implemented.

A request marked implemented must be supported by authoritative implementation or release evidence.

### PART XXI — ADMINISTRATIVE CHANGE MANAGEMENT

### 57\. Change management architecture

```text
src/change_management/
├── mod.rs
├── change_request.rs
├── change_set.rs
├── change_item.rs
├── change_context.rs
├── change_scope.rs
├── change_status.rs
├── change_revision.rs
│
├── planning/
│   ├── mod.rs
│   ├── change_plan.rs
│   ├── impact_assessment.rs
│   ├── dependency_assessment.rs
│   ├── compatibility_assessment.rs
│   ├── rollback_plan.rs
│   └── execution_requirements.rs
│
├── validation/
│   ├── mod.rs
│   ├── scope_validation.rs
│   ├── revision_validation.rs
│   ├── owner_validation_binding.rs
│   ├── security_requirement_binding.rs
│   └── approval_binding.rs
│
├── execution/
│   ├── mod.rs
│   ├── execution_request.rs
│   ├── execution_binding.rs
│   ├── execution_checkpoint.rs
│   ├── execution_result.rs
│   ├── execution_verification.rs
│   └── change_receipt.rs
│
└── recovery/
    ├── mod.rs
    ├── interrupted_change.rs
    ├── rollback_request.rs
    ├── compensation_binding.rs
    └── reconciliation.rs
```

### 58\. Administrative change lifecycle

Proposed

Record administrative intent.

Validated

Check scope, revisions, dependencies and owner requirements.

Authorised

Satisfy applicable security and approval requirements.

Scheduled or ready

Establish execution conditions.

Executing

Delegate to authoritative component interfaces.

Verifying

Confirm actual execution outcomes.

Completed

Persist administrative history and receipts.

Failures may produce rejected, cancelled, deferred, partially completed or reconciliation-required states.

Admin owns administrative change intent and its lifecycle.

Security and workflow own protective approval requirements. Application owns cross-component execution coordination.

### 59\. Rollback and compensation

Administrative rollback shall distinguish reversible and irreversible operations.

| Operation                   | Appropriate treatment                                          |
| --------------------------- | -------------------------------------------------------------- |
| Optional feature activation | Restore previous authorised configuration                      |
| Configuration revision      | Activate a compatible previous revision                        |
| Rollout stage               | Return to an approved earlier stage                            |
| Service upgrade             | Delegate to runtime release mechanism                          |
| Database migration          | Follow approved migration recovery plan                        |
| Financial posting           | Never erase; use authoritative financial correction mechanisms |
| Disclosed secret            | Rotation or revocation may be necessary                        |
| Distributed change          | Reconcile completed and incomplete operations                  |

Admin must not report rollback success merely because a rollback request was submitted.

### PART XXII — ADMINISTRATIVE OPERATIONS AND BULK MANAGEMENT

### 60\. Administrative operations

```text
src/administrative_operations/
├── mod.rs
├── operation.rs
├── operation_registry.rs
├── operation_descriptor.rs
├── operation_parameters.rs
├── operation_context.rs
├── operation_scope.rs
├── operation_validation.rs
├── operation_preview.rs
├── operation_execution_binding.rs
├── operation_receipt.rs
└── operation_result.rs
```

Operations shall use registered, typed and validated administrative commands.

Admin shall not expose unrestricted SQL execution, arbitrary filesystem access or arbitrary remote command execution as ordinary administrative capabilities.

### 61\. Bulk administration

```text
src/bulk_administration/
├── mod.rs
├── bulk_request.rs
├── bulk_operation.rs
├── bulk_scope.rs
├── bulk_selection.rs
├── bulk_plan.rs
├── bulk_validation.rs
├── bulk_preview.rs
├── bulk_checkpoint.rs
├── bulk_execution_binding.rs
├── item_result.rs
├── bulk_result.rs
├── cancellation.rs
└── reconciliation.rs
```

Bulk administration shall support large numbers of authorised administrative operations without loading every affected record into memory simultaneously.

Each item must retain its scope, validation result and execution outcome.

Bulk operations must not bypass per-resource authorisation requirements.

Partial completion shall be explicitly represented.

### PART XXIII — ADMINISTRATIVE SCHEDULING

### 62\. Scheduling architecture

```text
src/scheduling/
├── mod.rs
├── administrative_schedule.rs
├── schedule_reference.rs
├── schedule_context.rs
├── schedule_status.rs
├── schedule_revision.rs
├── schedule_validation.rs
├── schedule_registration.rs
├── schedule_update.rs
├── schedule_cancellation.rs
├── due_operation_binding.rs
├── missed_execution.rs
├── execution_receipt.rs
└── scheduler_binding.rs
```

Admin shall own the semantics of scheduled administrative operations.

It shall reuse authoritative automation and runtime scheduling infrastructure rather than implement a second general scheduler.

Scheduled administrative operations must be revalidated at execution time.

An operation authorised when scheduled may no longer be permitted when it becomes due.

### PART XXIV — HEALTH, DIAGNOSTICS AND STATISTICS

### 63\. Health architecture

```text
src/health/
├── mod.rs
├── health_reference.rs
├── health_observation_binding.rs
├── health_status.rs
├── health_freshness.rs
├── health_scope.rs
├── service_health_projection.rs
├── deployment_health_projection.rs
├── dependency_health_projection.rs
├── maintenance_health_binding.rs
└── health_summary.rs
```

The existing static `services_health()` output shall be migrated to actual runtime observations.

Supported health semantics should include:

| Status         | Meaning                                         |
| -------------- | ----------------------------------------------- |
| Healthy        | Supported by sufficiently fresh observations    |
| Degraded       | Operating with known limitations                |
| Unavailable    | Required functionality unavailable              |
| Maintenance    | Under an applicable maintenance restriction     |
| Unknown        | Insufficient evidence                           |
| Stale          | Last observation no longer sufficiently current |
| Not applicable | Service not present in this deployment          |

A missing observation shall never be automatically interpreted as healthy.

### 64\. Administrative dashboard

### Deployment overview

Illustrative interface — synthetic operational data

Registered services

### 12

Pending changes

### 4

Active rollouts

### 2

Maintenance windows

### 1

Service observations

Accounting

Healthy

Identity

Healthy

Documents

Healthy

Offline synchronisation

Degraded

Reporting

Healthy

External integration

Unknown

Actual dashboard data shall come from authorised, scoped observations.

### 65\. Diagnostics and statistics

```text
src/diagnostics/
├── mod.rs
├── administration_diagnostics.rs
├── configuration_diagnostics.rs
├── dependency_diagnostics.rs
├── rollout_diagnostics.rs
├── change_diagnostics.rs
├── compatibility_diagnostics.rs
├── statistics.rs
├── scoped_statistics.rs
├── diagnostic_projection.rs
└── redaction_binding.rs
```

The existing `stats()` functionality shall preserve its caller-scoped visibility guarantees.

Admin shall not implement another financial analytics engine or general monitoring infrastructure.

### PART XXV — ADMINISTRATIVE HISTORY AND EVIDENCE

### 66\. Administrative history architecture

```text
src/administrative_history/
├── mod.rs
├── administrative_change.rs
├── administrative_history_record.rs
├── administrative_history_reference.rs
├── actor_reference.rs
├── authentication_evidence_reference.rs
├── authorisation_evidence_reference.rs
├── approval_evidence_reference.rs
├── administrative_scope_reference.rs
├── previous_revision.rs
├── resulting_revision.rs
├── change_reason.rs
├── execution_receipt.rs
├── history_provenance.rs
├── history_projection.rs
├── legacy_actor_provenance.rs
└── audit_binding.rs
```

### 67\. Correction of caller-stated actor behaviour

The existing implementation explicitly documents that administrative audit records name the actor supplied by the caller.

The expanded implementation must distinguish:

```text
Authenticated actor
    The principal established by platform identity.

Represented actor
    The person or organisation on whose behalf an authorised
    operation is performed.

Claimed actor
    An unverified identifier supplied by an external request.

Execution actor
    The service or workload that actually executes the operation.
```

An unverified claimed actor must never replace authenticated actor evidence.

Historical records containing legacy actor claims shall retain their original contents and be marked with their actual provenance.

They must not be retroactively represented as cryptographically verified.

### 68\. Administrative history record

Each committed administrative change should retain:

```text
AdministrativeChange
├── Change identifier
├── Operation identifier
├── Administrative scope
├── Authenticated actor reference
├── Represented actor reference, when applicable
├── Execution actor reference
├── Authentication evidence reference
├── Authorisation evidence reference
├── Approval reference, when required
├── Previous configuration revision
├── Resulting configuration revision
├── Effective time
├── Execution outcome
├── Change reason
├── Recovery reference
└── Audit evidence reference
```

Admin owns administrative change semantics.

Independent audit, cryptographic evidence and security verification remain with their authoritative components.

### PART XXVI — PERSISTENCE AND DATA MODEL

### 69\. Persistence architecture

```text
src/persistence/
├── mod.rs
├── administrative_repository_contract.rs
├── feature_repository_contract.rs
├── configuration_repository_contract.rs
├── rollout_repository_contract.rs
├── request_repository_contract.rs
├── change_repository_contract.rs
├── history_repository_contract.rs
├── revision_requirements.rs
├── uniqueness_requirements.rs
├── transaction_requirements.rs
├── pagination_requirements.rs
└── persistence_result.rs
```

The existing `vimbai_store` adapter shall be reused.

Admin shall not implement a second database abstraction, storage engine, transaction coordinator or database-specific adapter.

New persistence contracts shall only be introduced where existing contracts cannot express required administrative semantics.

### 70\. Conceptual administrative data model

Conceptual relationships, not a frozen database schema.

### 71\. Existing record migration

| Existing record       | Expanded target                               |
| --------------------- | --------------------------------------------- |
| AdminFeatureOverride  | Scoped feature override                       |
| AdminOrgFeatureConfig | Organisation feature configuration            |
| AdminRolloutSchedule  | Rollout plan and schedule                     |
| AdminFeatureRequest   | Feature request lifecycle                     |
| AdminConfigOverride   | Scoped configuration revision                 |
| AdminAuditEntry       | Administrative history with legacy provenance |

Migration shall preserve identifiers, ownership boundaries and historical records wherever possible.

No new authoritative record shall be created solely to duplicate an existing record under a different name.

### PART XXVII — CONCURRENCY, ATOMICITY AND IDEMPOTENCY

### 72\. Concurrency requirements

```text
src/concurrency/
├── mod.rs
├── revision_conflict.rs
├── expected_revision.rs
├── concurrent_update.rs
├── change_conflict.rs
├── rollout_conflict.rs
├── idempotency_binding.rs
├── transaction_binding.rs
├── execution_claim_binding.rs
└── reconciliation_requirements.rs
```

These modules shall define administrative concurrency semantics, not implement another locking engine.

| Operation              | Required guarantee                                            |
| ---------------------- | ------------------------------------------------------------- |
| Feature update         | Concurrent changes cannot silently overwrite unrelated fields |
| Configuration update   | Expected revision must be respected                           |
| Rollout activation     | One effective activation per intended operation               |
| Schedule cancellation  | Consistent cancellation outcome                               |
| Feature request review | Conflicting reviews handled explicitly                        |
| Administrative change  | No fabricated success after partial execution                 |
| Bulk operation         | Individual outcomes retained                                  |
| History recording      | Consistent relationship to committed changes                  |
| Retry                  | No unintended duplicate administrative effects                |

### 73\. Atomicity boundaries

Where an administrative state change and its history can be committed in one supported transaction, they shall be committed consistently.

Where execution crosses independent components or deployments:

* Persist the administrative intent.

* Delegate execution using an authoritative operation reference.

* Record actual execution results.

* Reconcile uncertain outcomes.

* Complete the administrative change only after required verification.

Admin shall not claim global atomicity across unrelated systems when such guarantees are unavailable.

### PART XXVIII — OFFLINE ADMINISTRATION

### 74\. Offline administration architecture

```text
src/offline_administration/
├── mod.rs
├── offline_admin_context.rs
├── local_configuration.rs
├── cached_capability_projection.rs
├── cached_configuration_revision.rs
├── offline_change_request.rs
├── offline_change_status.rs
├── deferred_operation.rs
├── authority_freshness_binding.rs
├── entitlement_freshness_binding.rs
├── conflict_binding.rs
├── synchronisation_binding.rs
└── reconciliation.rs
```

### 75\. Offline operation support

| Administrative operation                  | Offline behaviour                           |
| ----------------------------------------- | ------------------------------------------- |
| Local preference changes                  | Supported when authorised                   |
| Local optional feature configuration      | Supported where applicable                  |
| Local configuration queries               | Supported using available state             |
| Local maintenance                         | Supported by local runtime                  |
| Local capability discovery                | Supported for installed components          |
| Remote service restart                    | Requires reachable execution infrastructure |
| Remote organisation configuration         | Deferred or restricted when unavailable     |
| Current external entitlement verification | Cannot be guaranteed offline                |
| Current remote revocation verification    | Cannot be guaranteed offline                |
| Federated deployment administration       | Requires applicable authority availability  |

Offline administration shall accurately represent stale information and deferred operations.

### 76\. Offline conflict handling

Administrative changes shall not universally use last-write-wins.

Conflicts involving:

* Security-related configuration.

* Organisation scope.

* Feature dependency requirements.

* Mandatory protections.

* Book ownership.

* Administrative authority.

* Concurrent configuration revisions.

must follow their authoritative conflict and reconciliation requirements.

Offline-sync owns replication and transport. Admin owns administrative conflict semantics.

### PART XXIX — RECOVERY AND RESILIENCE

### 77\. Recovery architecture

```text
src/recovery/
├── mod.rs
├── recovery_context.rs
├── incomplete_change.rs
├── interrupted_rollout.rs
├── interrupted_maintenance.rs
├── uncertain_execution.rs
├── configuration_recovery.rs
├── schedule_recovery.rs
├── history_reconciliation.rs
├── execution_reconciliation.rs
├── recovery_plan_binding.rs
└── recovery_result.rs
```

### 78\. Failure isolation

Admin shall safely handle:

| Failure                          | Required behaviour                                                   |
| -------------------------------- | -------------------------------------------------------------------- |
| Device power loss                | Recover committed administrative state                               |
| Interrupted configuration update | Preserve consistent revisions                                        |
| Failed rollout                   | Pause or reconcile affected rollout                                  |
| Unavailable organisation         | Avoid unnecessary disruption of unrelated organisations              |
| Unavailable component            | Report actual unavailability                                         |
| Interrupted maintenance          | Reconcile maintenance state                                          |
| Database failure                 | Do not fabricate successful changes                                  |
| Network partition                | Represent uncertain or deferred operations                           |
| Failed external execution        | Preserve intent and actual outcome                                   |
| Corrupted configuration          | Reject invalid configuration and recover through approved mechanisms |

Failure in one organisation must not unnecessarily bring down the entire Vimbai platform.

Admin shall not duplicate infrastructure disaster recovery or encrypted Book restoration.

### PART XXX — SECURITY AND ACCESS-CONTROL INTEGRATION

### 79\. Existing security contract integration

All applicable functionality from your locally implemented `domains/security/SECURITY_CONTRACT.md` shall be reused.

Admin must not create competing implementations of:

| Capability                          | Authoritative owner   |
| ----------------------------------- | --------------------- |
| Security policy evaluation          | Security              |
| Zero-trust enforcement              | Security              |
| Authentication assurance            | Identity and security |
| Administrative protective approvals | Security and workflow |
| Delegation restrictions             | Security              |
| Risk assessment                     | Security              |
| Cryptographic policy                | Security              |
| Key policy                          | Security              |
| Data protection                     | Security              |
| Resource protection                 | Security and runtime  |
| Quarantine                          | Security              |
| Incident response                   | Security              |
| Security evidence                   | Security              |
| General recovery policy             | Security              |

The administrative interface may expose authorised controls for these capabilities, but their implementations shall remain in their respective components.

### 80\. Protected administrative operations

Sensitive administrative operations may require stronger authentication, approval or separation of duties.

Examples include:

| Operation                       | Required integration             |
| ------------------------------- | -------------------------------- |
| Change administrative authority | RBAC, ABAC and security          |
| Modify authentication policy    | Identity and security            |
| Change encryption policy        | Security                         |
| Modify organisation ownership   | Tenancy and security             |
| Restore encrypted Book          | Books and security               |
| Activate privileged extension   | Security and runtime             |
| Change protected configuration  | Configuration owner and security |
| Export administrative history   | Access-control and audit         |
| Reveal sensitive configuration  | Security-controlled disclosure   |

Admin shall consume applicable protective decisions rather than independently determine their requirements.

### PART XXXI — CROSS-COMPONENT INTEGRATION

### 81\. Integration architecture

```text
src/integration/
├── mod.rs
│
├── identity/
│   ├── mod.rs
│   ├── authenticated_actor_binding.rs
│   └── authentication_evidence_binding.rs
│
├── access_control/
│   ├── mod.rs
│   ├── administrative_permission_binding.rs
│   └── authorisation_reference.rs
│
├── security/
│   ├── mod.rs
│   ├── security_requirement_binding.rs
│   ├── protective_decision_binding.rs
│   ├── approval_reference.rs
│   └── security_evidence_binding.rs
│
├── tenancy/
│   ├── mod.rs
│   ├── organisation_reference.rs
│   └── organisation_operation_binding.rs
│
├── books/
│   ├── mod.rs
│   ├── book_reference.rs
│   ├── book_configuration_binding.rs
│   └── book_operation_binding.rs
│
├── monetisation/
│   ├── mod.rs
│   ├── entitlement_reference.rs
│   └── capability_entitlement_binding.rs
│
├── workflow/
│   ├── mod.rs
│   ├── workflow_request_binding.rs
│   └── approval_result_binding.rs
│
├── automation/
│   ├── mod.rs
│   └── scheduled_operation_binding.rs
│
├── runtime/
│   ├── mod.rs
│   ├── runtime_operation_binding.rs
│   ├── health_observation_binding.rs
│   └── resource_configuration_binding.rs
│
├── documents/
│   ├── mod.rs
│   └── document_operation_binding.rs
│
├── audit/
│   ├── mod.rs
│   └── administrative_evidence_binding.rs
│
├── offline_sync/
│   ├── mod.rs
│   └── administrative_sync_binding.rs
│
├── notifications/
│   ├── mod.rs
│   └── administrative_notification_binding.rs
│
└── application/
    ├── mod.rs
    ├── operation_execution_binding.rs
    └── change_reconciliation_binding.rs
```

These paths represent candidate integration responsibilities.

Existing compatible contracts shall be reused directly. An unnecessary wrapper or duplicate interface shall not be created simply because a candidate file appears in this design.

Dependency direction shall remain acyclic.

### 82\. End-to-end administrative operation

Platform identity

Establish authenticated actor evidence.

Tenancy and Books

Resolve the applicable administrative scope.

Access-control

Evaluate applicable administrative permissions.

Security

Evaluate protective requirements.

Admin

Validate administrative intent and configuration.

Application

Coordinate the authorised operation.

Authoritative component

Validate and execute its own operation.

Database and events

Persist results and publish applicable events.

Admin and audit

Record administrative outcome and evidence references.

### PART XXXII — LEDGER AND FINANCIAL INTEGRITY BOUNDARY

### 83\. Prohibited duplication of ledger-core

The administration crate must never implement:

```text
Ledger accounts
Journal entries
Debit and credit balancing
Monetary arithmetic
Financial posting
Ledger hash chains
Financial transaction reversal
Ledger reconciliation
Ledger transaction sequencing
Accounting recognition
Financial period closing
Financial statement calculation
```

These responsibilities belong to ledger-core, ledger-services, accounting and applicable financial domains.

### 84\. Financial administration limitations

| Administrative request            | Required behaviour                                     |
| --------------------------------- | ------------------------------------------------------ |
| Disable double-entry validation   | Reject                                                 |
| Rewrite committed journal entry   | Reject                                                 |
| Delete required financial history | Reject                                                 |
| Change Book base currency         | Delegate to authoritative accounting and Book rules    |
| Change fiscal calendar            | Delegate to accounting                                 |
| Enable financial reporting        | Configure optional availability only                   |
| Restore a Book                    | Delegate to Books and ledger verification              |
| Correct an erroneous posting      | Delegate to authorised financial correction mechanisms |

Admin shall not require financial periods to close before making financial information available.

Vimbai's immediate financial processing and reporting requirements remain with the financial components.

### PART XXXIII — ENCRYPTED BOOK ADMINISTRATION

### 85\. Encrypted format integration

The proposed encrypted Book formats shall remain under their authoritative container infrastructure.

| Format     | Administrative responsibility                         |
| ---------- | ----------------------------------------------------- |
| .vbook     | Coordinate authorised Book operations                 |
| .vbooks    | Coordinate applicable collection operations           |
| .vbackup   | Coordinate authorised backup and restoration requests |
| .vdelta    | Coordinate applicable update administration           |
| .vdoc      | Coordinate authorised document administration         |
| .vtemplate | Coordinate approved template availability             |

Admin shall not implement the formats, encryption algorithms, decryption keys or container readers.

Administrative authority does not establish possession of a decryption key.

A Vimbai administrator must not possess a universal master key capable of opening every user's encrypted Book.

### PART XXXIV — DOCUMENT ADMINISTRATION

### 86\. Universal document capability administration

Admin shall support administrative configuration for applicable document capabilities without owning document content or lifecycle.

This includes all document families previously discussed.

| Document family            | Administrative responsibility                          |
| -------------------------- | ------------------------------------------------------ |
| Sales and commercial       | Configure applicable document capabilities             |
| Procurement                | Configure applicable procurement document availability |
| Accounting and financial   | Configure permitted financial document interfaces      |
| Inventory and warehouse    | Configure applicable document capabilities             |
| HR and payroll             | Coordinate authorised document administration          |
| Legal and contracts        | Configure applicable protected capabilities            |
| Governance                 | Coordinate governance document availability            |
| Tax and statutory          | Configure applicable jurisdictional capabilities       |
| Banking and treasury       | Configure applicable document integrations             |
| Assets and property        | Configure applicable asset document capabilities       |
| Budgeting and planning     | Apply capability and entitlement configuration         |
| Manufacturing              | Configure applicable document interfaces               |
| Logistics and trade        | Configure approved integrations                        |
| Insurance and actuarial    | Configure applicable capabilities                      |
| Audit, risk and compliance | Coordinate protected administrative operations         |
| Projects                   | Configure applicable document availability             |
| Government                 | Configure institutional document capabilities          |
| Nonprofit and community    | Configure applicable document capabilities             |
| Personal and household     | Configure applicable Book-specific capabilities        |
| General administration     | Configure administrative document availability         |

Document templates, revisions, signatures, retention, extraction and archival remain with documents and their authoritative integrations.

### PART XXXV — MONETISATION INTEGRATION

### 87\. Commercial and administrative separation

Administrative feature availability shall remain distinct from commercial entitlement.

For example:

| Capability                        | Personal Basic                | Applicable paid Personal tier            |
| --------------------------------- | ----------------------------- | ---------------------------------------- |
| Core permitted bookkeeping        | Available                     | Available                                |
| Budgeting                         | Not entitled                  | Subject to applicable subscription       |
| Financial analysis                | Not entitled                  | Subject to applicable subscription       |
| Managed cloud storage             | Not entitled                  | Subject to applicable subscription       |
| Administrative feature activation | Cannot grant paid entitlement | Cannot override entitlement restrictions |

The existing seed catalogue marks budgeting enabled by default. This must not independently grant budgeting access to Personal Basic users.

Admin shall not own pricing, subscription billing, payment collection or commercial entitlement calculation.

### PART XXXVI — ADMINISTRATIVE EVENTS

### 88\. Event architecture

```text
src/events/
├── mod.rs
├── administrative_event.rs
├── feature_registered.rs
├── feature_state_changed.rs
├── configuration_changed.rs
├── configuration_revision_activated.rs
├── rollout_scheduled.rs
├── rollout_activated.rs
├── rollout_paused.rs
├── rollout_completed.rs
├── rollout_cancelled.rs
├── feature_request_submitted.rs
├── feature_request_reviewed.rs
├── administrative_change_proposed.rs
├── administrative_change_completed.rs
├── maintenance_started.rs
├── maintenance_completed.rs
├── administrative_operation_failed.rs
└── publication_binding.rs
```

Admin owns administrative event semantics.

Platform events shall own publication, transport, subscriptions, delivery and retry infrastructure.

Administrative events must not contain plaintext secrets or unnecessarily disclose protected financial information.

### PART XXXVII — MIGRATION AND COMPATIBILITY

### 89\. Migration architecture

```text
src/migration/
├── mod.rs
├── migration_plan.rs
├── legacy_feature_catalogue.rs
├── legacy_feature_status.rs
├── legacy_feature_override.rs
├── legacy_organisation_configuration.rs
├── legacy_dependency_rules.rs
├── legacy_rollout_schedule.rs
├── legacy_feature_request.rs
├── legacy_configuration_override.rs
├── legacy_audit_entry.rs
├── legacy_actor_provenance.rs
├── legacy_health_catalogue.rs
├── migration_validation.rs
├── migration_checkpoint.rs
├── migration_receipt.rs
└── reconciliation.rs
```

### 90\. Compatibility architecture

```text
src/compatibility/
├── mod.rs
├── legacy_admin_exports.rs
├── legacy_feature_commands.rs
├── legacy_feature_responses.rs
├── legacy_configuration_commands.rs
├── legacy_configuration_responses.rs
├── legacy_rollout_commands.rs
├── legacy_request_commands.rs
├── legacy_audit_responses.rs
├── legacy_health_responses.rs
├── legacy_service_routes.rs
├── legacy_error_codes.rs
├── contract_version.rs
├── deprecation.rs
└── compatibility_validation.rs
```

### 91\. Existing interface migration

| Existing interface      | Migration direction                             |
| ----------------------- | ----------------------------------------------- |
| features()              | Feature registry projection                     |
| feature()               | Scoped feature lookup                           |
| categories()            | Registered category projection                  |
| update_feature()        | Validated feature change                        |
| set_feature_state()     | Optional feature activation lifecycle           |
| organization_features() | Organisation capability projection              |
| set_org_feature()       | Authorised organisation configuration           |
| dependencies()          | Dependency graph evaluation                     |
| schedules()             | Rollout schedule projection                     |
| schedule()              | Validated rollout plan                          |
| cancel_schedule()       | Explicit rollout cancellation                   |
| submit_request()        | Authenticated feature request submission        |
| requests()              | Scoped request listing                          |
| request()               | Scoped request lookup                           |
| review_request()        | Authorised review lifecycle                     |
| withdraw_request()      | Validated withdrawal                            |
| config()                | Configuration registry projection               |
| config_entry()          | Scoped configuration query                      |
| set_config()            | Validated configuration revision                |
| record()                | Authoritative administrative history            |
| create_audit()          | Authenticated evidence-bound history submission |
| audit()                 | Scoped administrative history                   |
| services_health()       | Actual health observation projection            |
| stats()                 | Authorised administrative statistics            |

Compatibility must not preserve an authentication, authorisation or financial integrity bypass.

### PART XXXVIII — ERROR SEMANTICS

### 92\. Error architecture

```text
src/errors/
├── mod.rs
├── administrative_error.rs
├── scope_error.rs
├── feature_error.rs
├── capability_error.rs
├── dependency_error.rs
├── configuration_error.rs
├── rollout_error.rs
├── change_error.rs
├── request_error.rs
├── maintenance_error.rs
├── revision_error.rs
├── compatibility_error.rs
├── execution_error.rs
├── persistence_error_binding.rs
└── public_error_projection.rs
```

Proposed semantic error categories include:

```text
UnknownAdministrativeScope
UnsupportedAdministrativeScope
AdministrativeAuthorityRequired
InvalidFeature
UnknownCapability
CapabilityUnavailable
MandatoryCapability
InvalidFeatureState
DependencyUnsatisfied
DependencyCycle
InvalidConfiguration
UnknownConfigurationKey
ConfigurationOwnerRequired
ProtectedConfiguration
RevisionConflict
InvalidRollout
RolloutConflict
InvalidSchedule
InvalidAdministrativeRequest
ApprovalRequired
SecurityRequirementUnsatisfied
EntitlementUnavailable
ExecutionDeferred
ExecutionIndeterminate
PartialCompletion
RecoveryRequired
ResourceBudgetExceeded
UnsupportedContractVersion
PersistenceFailure
```

These are proposed categories, not verified existing enum variants.

Public errors shall avoid leaking sensitive configuration, protected scope information or unnecessary internal details.

### PART XXXIX — DECLARATIVE CATALOGUES

### 93\. Catalogue structure

```text
catalog/
├── README.md
├── registry.json
│
├── capabilities/
│   ├── registry.json
│   ├── descriptors/
│   └── migrations/
│
├── features/
│   ├── registry.json
│   ├── categories.json
│   ├── definitions/
│   └── migrations/
│
├── configuration/
│   ├── registry.json
│   ├── schemas/
│   ├── defaults/
│   └── migrations/
│
├── dependencies/
│   ├── registry.json
│   └── definitions/
│
├── deployment_profiles/
│   ├── local.json
│   ├── offline.json
│   ├── self_hosted.json
│   ├── managed.json
│   └── federated.json
│
├── administrative_operations/
│   ├── registry.json
│   └── definitions/
│
├── rollout_profiles/
│   ├── percentage.json
│   ├── staged.json
│   └── targeted.json
│
├── maintenance_profiles/
├── error_codes/
├── message_catalogues/
└── legacy/
    └── seeds.json
```

The existing `src/seeds.json` shall remain the migration source until its replacement is verified.

The final catalogue must not duplicate the authoritative service catalogue, Book type registry, permission catalogue or security policy catalogue.

### PART XL — MACHINE-READABLE CONTRACTS

### 94\. Contract structure

```text
contracts/
├── README.md
├── registry.json
│
├── schemas/
│   ├── administrative-scope.schema.json
│   ├── administrative-operation.schema.json
│   ├── capability-descriptor.schema.json
│   ├── feature-definition.schema.json
│   ├── feature-override.schema.json
│   ├── feature-configuration.schema.json
│   ├── dependency.schema.json
│   ├── configuration-descriptor.schema.json
│   ├── configuration-revision.schema.json
│   ├── rollout-plan.schema.json
│   ├── rollout-schedule.schema.json
│   ├── administrative-request.schema.json
│   ├── feature-request.schema.json
│   ├── administrative-change.schema.json
│   ├── maintenance-plan.schema.json
│   ├── resource-configuration.schema.json
│   ├── administrative-history.schema.json
│   └── administrative-event.schema.json
│
├── requirements/
│   ├── invariants.json
│   ├── functional-requirements.json
│   ├── integration-requirements.json
│   └── acceptance-criteria.json
│
├── state_machines/
│   ├── feature-lifecycle.json
│   ├── configuration-lifecycle.json
│   ├── rollout-lifecycle.json
│   ├── request-lifecycle.json
│   ├── maintenance-lifecycle.json
│   └── change-lifecycle.json
│
└── compatibility/
    ├── supported-versions.json
    ├── legacy-mappings.json
    └── migration-requirements.json
```

Published contracts shall follow Vimbai's authoritative repository-wide contract conventions.

If the root contract directory already owns a published schema, the crate shall reference it instead of maintaining a competing copy.

### PART XLI — FORMAL SPECIFICATIONS

### 95\. Specification structure

```text
specifications/
├── README.md
├── ADMINISTRATIVE-SCOPES.md
├── ADMINISTRATIVE-AUTHORITY.md
├── CAPABILITY-REGISTRATION.md
├── FEATURE-RESOLUTION.md
├── FEATURE-DEPENDENCIES.md
├── CONFIGURATION-SEMANTICS.md
├── CONFIGURATION-INHERITANCE.md
├── CONFIGURATION-REVISIONS.md
├── ROLLOUT-ASSIGNMENT.md
├── ROLLOUT-LIFECYCLE.md
├── ADMINISTRATIVE-REQUESTS.md
├── CHANGE-LIFECYCLE.md
├── MAINTENANCE-LIFECYCLE.md
├── ADMINISTRATIVE-HISTORY.md
├── OFFLINE-ADMINISTRATION.md
├── CONCURRENCY-SEMANTICS.md
├── RECOVERY-SEMANTICS.md
└── COMPATIBILITY.md
```

Each specification shall define precise processing semantics, valid states, invalid states, failure behaviour and conformance requirements.

### PART XLII — ADMINISTRATIVE INVARIANTS

### 96\. Normative requirements

| Requirement | Mandatory invariant                                                      |
| ----------- | ------------------------------------------------------------------------ |
| ADM-INV-001 | Every administrative operation has an applicable scope                   |
| ADM-INV-002 | Administrative scope does not independently establish permission         |
| ADM-INV-003 | Administrative actors are bound to authoritative authentication evidence |
| ADM-INV-004 | Unverified actor claims cannot replace authenticated identity            |
| ADM-INV-005 | Mandatory financial safeguards cannot be disabled                        |
| ADM-INV-006 | Mandatory security safeguards cannot be disabled                         |
| ADM-INV-007 | Feature activation cannot grant commercial entitlement                   |
| ADM-INV-008 | Feature registration cannot establish implementation readiness           |
| ADM-INV-009 | Unknown capabilities cannot be silently activated                        |
| ADM-INV-010 | Configuration changes respect authoritative ownership                    |
| ADM-INV-011 | Configuration values satisfy applicable schemas                          |
| ADM-INV-012 | Configuration revisions remain traceable                                 |
| ADM-INV-013 | Concurrent changes cannot silently corrupt configuration                 |
| ADM-INV-014 | Dependency cycles are rejected                                           |
| ADM-INV-015 | Rollout assignment is reproducible                                       |
| ADM-INV-016 | Scheduled operations are revalidated before execution                    |
| ADM-INV-017 | Sensitive configuration remains protected                                |
| ADM-INV-018 | Administrative history does not expose plaintext secrets                 |
| ADM-INV-019 | Service health is based on actual observations                           |
| ADM-INV-020 | Unknown health is not represented as healthy                             |
| ADM-INV-021 | Offline administration represents evidence limitations                   |
| ADM-INV-022 | Partial completion remains explicitly represented                        |
| ADM-INV-023 | Retried operations do not create unintended duplicate effects            |
| ADM-INV-024 | Administrative history retains actual provenance                         |
| ADM-INV-025 | Book administration does not establish decryption authority              |
| ADM-INV-026 | Tenant isolation remains enforced                                        |
| ADM-INV-027 | Administrative operations cannot rewrite committed ledger history        |
| ADM-INV-028 | Feature retirement preserves applicable historical records               |
| ADM-INV-029 | Administrative rollback cannot bypass authoritative domain rules         |
| ADM-INV-030 | Independent deployments retain their administrative sovereignty          |
| ADM-INV-031 | One organisation's failure does not unnecessarily disable others         |
| ADM-INV-032 | Bulk operations retain individual execution outcomes                     |
| ADM-INV-033 | Administrative configuration does not duplicate domain policies          |
| ADM-INV-034 | Extensions cannot bypass protective requirements                         |
| ADM-INV-035 | Every administrative capability has one authoritative implementation     |

These requirement identifiers are proposed and shall be reconciled with the repository's existing requirement namespace.

### PART XLIII — TESTING ARCHITECTURE

### 97\. Comprehensive test structure

```text
tests/
├── conformance/
├── integration/
├── foundation/
├── administrative_scopes/
├── deployment/
├── organisations/
├── books/
├── users/
├── capabilities/
│
├── features/
│   ├── feature_registration.rs
│   ├── feature_activation.rs
│   ├── mandatory_feature_protection.rs
│   ├── feature_override_isolation.rs
│   └── feature_resolution.rs
│
├── dependencies/
│   ├── direct_dependencies.rs
│   ├── transitive_dependencies.rs
│   ├── dependency_cycles.rs
│   └── deactivation_impact.rs
│
├── configuration/
│   ├── schema_validation.rs
│   ├── revision_validation.rs
│   ├── field_specific_merge.rs
│   ├── owner_validation.rs
│   ├── inheritance.rs
│   └── sensitive_configuration.rs
│
├── rollout/
│   ├── deterministic_assignment.rs
│   ├── schedule_activation.rs
│   ├── rollout_cancellation.rs
│   ├── rollout_pause.rs
│   └── rollout_recovery.rs
│
├── administrative_requests/
├── feature_requests/
├── change_management/
├── bulk_administration/
├── maintenance/
├── services/
├── health/
├── resources/
├── quotas/
├── extensions/
├── scheduling/
├── administrative_history/
├── security_integration/
├── identity_integration/
├── access_control_integration/
├── tenancy_integration/
├── books_integration/
├── monetisation_integration/
├── ledger_boundary/
├── offline/
├── concurrency/
├── recovery/
├── fault_injection/
├── property/
├── fuzz/
├── migration/
├── compatibility/
└── scale/
```

Cargo test targets and nested test modules shall be explicitly wired so that every required test actually executes.

### 98\. Mandatory acceptance scenarios

| Scenario                                                 | Expected outcome                           |
| -------------------------------------------------------- | ------------------------------------------ |
| User changes own optional feature                        | Other users unaffected                     |
| User changes unrelated organisation feature              | Rejected                                   |
| Caller supplies false audit actor                        | Cannot become authoritative actor          |
| Administrator disables ledger balancing                  | Rejected                                   |
| Administrator disables mandatory MFA                     | Rejected                                   |
| Administrator enables paid feature for non-entitled user | Entitlement remains unsatisfied            |
| Unknown feature is activated                             | Rejected                                   |
| Feature dependency cycle                                 | Rejected                                   |
| Invalid configuration type                               | Rejected                                   |
| Concurrent configuration updates                         | Consistent result or explicit conflict     |
| Sensitive configuration query                            | Masked or authorised disclosure            |
| Static health data without observation                   | Unknown or stale                           |
| Scheduled operation loses authorisation                  | Execution rejected or deferred             |
| Repeated administrative operation                        | No unintended duplicate effects            |
| Interrupted rollout                                      | Recoverable state                          |
| Failed bulk operation item                               | Individual failure retained                |
| Unauthorised encrypted Book access                       | Rejected                                   |
| Offline configuration conflict                           | Authoritative reconciliation               |
| Historical legacy audit actor                            | Original provenance preserved              |
| Failure in one organisation                              | Unrelated organisations remain operational |

### 99\. Existing test preservation

The current ten documented test scenarios shall be migrated into the expanded verification architecture.

The test expecting caller-stated audit actors shall be replaced with tests distinguishing authenticated actors from unverified claims.

The existing sensitive-value masking tests shall be expanded to verify authorisation, secret references and redacted history.

### PART XLIV — PERFORMANCE AND SCALABILITY

### 100\. Benchmark architecture

```text
benches/
├── feature_lookup.rs
├── capability_resolution.rs
├── dependency_resolution.rs
├── configuration_lookup.rs
├── configuration_inheritance.rs
├── configuration_revision.rs
├── rollout_assignment.rs
├── administrative_change.rs
├── bulk_administration.rs
├── scoped_history_query.rs
├── concurrent_configuration.rs
└── deployment_projection.rs
```

Benchmarks shall measure:

* Query latency.

* Administrative operation throughput.

* Memory consumption.

* Dependency graph resolution cost.

* Configuration resolution cost.

* Concurrent update behaviour.

* Large catalogue behaviour.

* Large organisation and deployment inventories.

* Administrative history growth.

* Recovery and reconciliation cost.

Performance objectives shall be established using measured workloads and supported deployment profiles, not fabricated universal throughput claims.

### 101\. Scalability requirements

| Area                    | Required design                                     |
| ----------------------- | --------------------------------------------------- |
| Feature registry        | Indexed, versioned lookup                           |
| Configuration           | Scoped queries and revision-aware resolution        |
| Dependency graph        | Bounded, cycle-safe traversal                       |
| Administrative history  | Cursor-based pagination                             |
| Bulk operations         | Streaming and checkpointed execution                |
| Rollout assignment      | Reproducible assignment without scanning every user |
| Health projections      | Freshness-aware, scoped observations                |
| Offline administration  | Incremental state reconciliation                    |
| Distributed deployments | Failure isolation and independent authority         |

Caching may improve administrative projections, but cached configuration must not override authoritative security or revocation requirements.

### PART XLV — FIXTURES AND EXAMPLES

### 102\. Fixtures

```text
fixtures/
├── legacy_catalogue/
├── feature_definitions/
├── capability_descriptors/
├── configuration_schemas/
├── configuration_revisions/
├── dependency_graphs/
├── rollout_plans/
├── administrative_requests/
├── feature_requests/
├── maintenance_plans/
├── health_observations/
├── administrative_history/
├── migration_cases/
├── concurrency_cases/
├── offline_cases/
└── recovery_cases/
```

Fixtures shall contain synthetic data and non-production identifiers.

### 103\. Examples

```text
examples/
├── register_capability.rs
├── configure_optional_feature.rs
├── resolve_effective_configuration.rs
├── validate_feature_dependencies.rs
├── schedule_rollout.rs
├── submit_feature_request.rs
├── propose_administrative_change.rs
├── schedule_maintenance.rs
├── query_service_health.rs
├── administer_offline.rs
└── reconcile_administrative_change.rs
```

Examples must use actual supported interfaces and shall not contain placeholder success responses.

### PART XLVI — ADMINISTRATIVE USER INTERFACE

### 104\. Universal administration interface

The administration crate shall expose authorised administrative projections and operations.

Actual user-interface implementation remains with the appropriate application and client layers.

### Vimbai Administration

Illustrative enterprise deployment

Management

Deployments

Organisations

Books

Accounts

Capabilities

Features

Configuration

Rollouts

Releases

Operations

Service health

Resources

Extensions

Maintenance

Requests

Change history

Security

Recovery

Changes

### 105\. Context-sensitive navigation

An individual using Vimbai Personal shall not be overwhelmed with enterprise administrative controls.

### Personal Book

Illustrative local settings

Account

Book settings

Available features

Backup settings

Security

Local storage

### Institutional deployment

Illustrative authorised controls

Organisation settings

Access management

Capabilities

Rollouts

Service health

Change history

Navigation visibility shall be based on actual capabilities, context and applicable permissions.

Hiding an interface is not a substitute for server-side or local-runtime authorisation.

### PART XLVII — COMPLETE DOCUMENTATION ARCHITECTURE

### 106\. Root documentation

```text
rust/crates/platform/admin/
├── AGENTS.md
├── Cargo.toml
├── README.md
├── ADMIN-DESIGN.md
├── ADMIN-CONTRACT.md
└── CHANGELOG.md
```

| Document          | Mandatory purpose                                      |
| ----------------- | ------------------------------------------------------ |
| AGENTS.md         | Crate-specific engineering governance                  |
| Cargo.toml        | Package identity, dependencies and build configuration |
| README.md         | Purpose, public interfaces and supported capabilities  |
| ADMIN-DESIGN.md   | Master architectural design                            |
| ADMIN-CONTRACT.md | Normative behaviour, interfaces and invariants         |
| CHANGELOG.md      | Controlled implementation and compatibility history    |

### 107\. Specialised documentation

```text
docs/
├── RESPONSIBILITY_BOUNDARIES.md
├── DEPENDENCY_CONTRACT.md
├── DATA_MODEL.md
├── INVARIANTS.md
├── ADMINISTRATIVE_SCOPES.md
├── ADMINISTRATIVE_AUTHORITY.md
├── FEATURE_MANAGEMENT.md
├── CAPABILITY_REGISTRY.md
├── FEATURE_DEPENDENCIES.md
├── CONFIGURATION_MODEL.md
├── CONFIGURATION_INHERITANCE.md
├── CONFIGURATION_REVISIONS.md
├── ROLLOUT_MANAGEMENT.md
├── RELEASE_ADMINISTRATION.md
├── DEPLOYMENT_ADMINISTRATION.md
├── ORGANISATION_ADMINISTRATION.md
├── BOOK_ADMINISTRATION.md
├── USER_ADMINISTRATION.md
├── SERVICE_ADMINISTRATION.md
├── CHANGE_MANAGEMENT.md
├── MAINTENANCE.md
├── EXTENSION_ADMINISTRATION.md
├── RESOURCE_ADMINISTRATION.md
├── QUOTA_ADMINISTRATION.md
├── ADMINISTRATIVE_REQUESTS.md
├── FEATURE_REQUESTS.md
├── BULK_ADMINISTRATION.md
├── SCHEDULING.md
├── HEALTH_PROJECTIONS.md
├── SECURITY_INTEGRATION.md
├── ACCESS_CONTROL_INTEGRATION.md
├── IDENTITY_INTEGRATION.md
├── TENANCY_INTEGRATION.md
├── BOOKS_INTEGRATION.md
├── DOCUMENTS_INTEGRATION.md
├── MONETISATION_INTEGRATION.md
├── LEDGER_BOUNDARIES.md
├── WORKFLOW_INTEGRATION.md
├── RUNTIME_INTEGRATION.md
├── OFFLINE_ADMINISTRATION.md
├── ADMINISTRATIVE_HISTORY.md
├── PERSISTENCE.md
├── CONCURRENCY.md
├── RECOVERY.md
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

### 108\. Architecture documents

```text
docs/architecture/
├── OVERVIEW.md
├── CONTROL_PLANE_MODEL.md
├── ADMINISTRATIVE_SCOPE_MODEL.md
├── ADMINISTRATIVE_AUTHORITY_MODEL.md
├── DEPLOYMENT_MODEL.md
├── CAPABILITY_MODEL.md
├── FEATURE_MODEL.md
├── DEPENDENCY_MODEL.md
├── CONFIGURATION_MODEL.md
├── INHERITANCE_MODEL.md
├── ROLLOUT_MODEL.md
├── RELEASE_MODEL.md
├── MAINTENANCE_MODEL.md
├── RESOURCE_MODEL.md
├── CHANGE_MODEL.md
├── REQUEST_MODEL.md
├── HISTORY_MODEL.md
├── OFFLINE_MODEL.md
├── CONCURRENCY_MODEL.md
├── RECOVERY_MODEL.md
└── INTEGRATION_MODEL.md
```

### 109\. Subsystem documents

```text
docs/subsystems/
├── FOUNDATION.md
├── CONTRACTS.md
├── ADMINISTRATION.md
├── ADMINISTRATIVE_SCOPES.md
├── DEPLOYMENT.md
├── ORGANISATIONS.md
├── BOOKS.md
├── USERS.md
├── CAPABILITIES.md
├── FEATURES.md
├── DEPENDENCIES.md
├── CONFIGURATION.md
├── CONFIGURATION_INHERITANCE.md
├── OVERRIDES.md
├── ROLLOUT.md
├── RELEASES.md
├── SERVICES.md
├── MAINTENANCE.md
├── EXTENSIONS.md
├── RESOURCES.md
├── QUOTAS.md
├── ADMINISTRATIVE_REQUESTS.md
├── FEATURE_REQUESTS.md
├── CHANGE_MANAGEMENT.md
├── ADMINISTRATIVE_OPERATIONS.md
├── BULK_ADMINISTRATION.md
├── SCHEDULING.md
├── HEALTH.md
├── DIAGNOSTICS.md
├── ADMINISTRATIVE_HISTORY.md
├── PERSISTENCE.md
├── CONCURRENCY.md
├── INTEGRATION.md
├── EVENTS.md
├── OFFLINE_ADMINISTRATION.md
├── RECOVERY.md
├── MIGRATION.md
├── COMPATIBILITY.md
└── ERRORS.md
```

### 110\. Operational documentation

```text
docs/operations/
├── DEPLOYMENT_REGISTRATION.md
├── FEATURE_REGISTRATION.md
├── FEATURE_ACTIVATION.md
├── FEATURE_DEACTIVATION.md
├── CONFIGURATION_UPDATE.md
├── CONFIGURATION_ROLLBACK.md
├── ROLLOUT_SCHEDULING.md
├── ROLLOUT_ACTIVATION.md
├── ROLLOUT_CANCELLATION.md
├── RELEASE_COORDINATION.md
├── MAINTENANCE_SCHEDULING.md
├── RESOURCE_CONFIGURATION.md
├── EXTENSION_ACTIVATION.md
├── FEATURE_REQUEST_REVIEW.md
├── ADMINISTRATIVE_CHANGE.md
├── BULK_ADMINISTRATION.md
├── OFFLINE_ADMINISTRATION.md
├── ADMINISTRATIVE_RECOVERY.md
└── HISTORY_VERIFICATION.md
```

### 111\. Verification evidence

```text
docs/evidence/
├── README.md
├── REPOSITORY_BASELINE.md
├── SOURCE_INSPECTION.md
├── DEPENDENCY_INSPECTION.md
├── CONSUMER_INSPECTION.md
├── SECURITY_RECONCILIATION.md
├── CONTRACT_TRACEABILITY.md
├── MIGRATION_EVIDENCE.md
├── TEST_EVIDENCE.md
├── BENCHMARK_EVIDENCE.md
├── CONCURRENCY_EVIDENCE.md
├── RECOVERY_EVIDENCE.md
├── COMPATIBILITY_EVIDENCE.md
├── KNOWN_LIMITATIONS.md
└── DESIGN_FREEZE_EVIDENCE.md
```

Evidence documents shall record actual inspection and execution results.

They must not contain invented passing tests, benchmark measurements or readiness certifications.

### 112\. Individual source-file documentation

Every approved source path shall have a corresponding detailed implementation contract.

```text
docs/components/
├── LIB-CONTRACT.md
├── ADMIN-CONTRACT.md
├── SEEDS-CONTRACT.md
│
├── foundation/
│   ├── DESIGN.md
│   ├── MOD-CONTRACT.md
│   ├── ADMINISTRATIVE-ID-CONTRACT.md
│   ├── REVISION-CONTRACT.md
│   └── VALIDATION-CONTRACT.md
│
├── features/
│   ├── DESIGN.md
│   ├── MOD-CONTRACT.md
│   ├── FEATURE-CONTRACT.md
│   ├── FEATURE-REGISTRY-CONTRACT.md
│   ├── lifecycle/
│   ├── activation/
│   ├── queries/
│   └── resolution/
│
├── configuration/
│   ├── DESIGN.md
│   ├── MOD-CONTRACT.md
│   ├── CONFIGURATION-CONTRACT.md
│   ├── CONFIGURATION-SCHEMA-CONTRACT.md
│   ├── registration/
│   ├── validation/
│   ├── lifecycle/
│   ├── queries/
│   └── sensitive/
│
└── ... # Mirror every remaining approved source path
```

The ellipsis represents a mandatory recursive documentation mapping, not completed individual contracts.

### 113\. Mandatory file-level contract sections

Every implementation file shall have the applicable sections required by repository governance, including:

| Section             | Required contents                          |
| ------------------- | ------------------------------------------ |
| PURPOSE             | Exact file responsibility                  |
| STATUS              | Actual readiness and implementation status |
| OWNERSHIP           | Authoritative component                    |
| SCOPE               | Included functionality                     |
| NON_SCOPE           | Explicit exclusions                        |
| DEPENDENCIES        | Approved dependencies                      |
| CONSUMERS           | Verified consumers                         |
| PUBLIC_INTERFACES   | Types, functions and traits                |
| INPUTS              | Input semantics                            |
| OUTPUTS             | Output guarantees                          |
| PRECONDITIONS       | Required execution conditions              |
| POSTCONDITIONS      | Successful-operation guarantees            |
| INVARIANTS          | Conditions that must remain true           |
| ALGORITHMS          | Processing semantics                       |
| STATE_TRANSITIONS   | Permitted lifecycle changes                |
| PERSISTENCE         | Storage requirements                       |
| ATOMICITY           | Transaction requirements                   |
| CONCURRENCY         | Concurrent-operation behaviour             |
| IDEMPOTENCY         | Retry semantics                            |
| DETERMINISM         | Reproducibility requirements               |
| SECURITY            | Existing security contract references      |
| PRIVACY             | Data protection requirements               |
| OFFLINE_BEHAVIOUR   | Disconnected-operation semantics           |
| RESOURCE_BEHAVIOUR  | Resource requirements                      |
| SCALABILITY         | Supported growth characteristics           |
| FAILURE_MODES       | Error and failure handling                 |
| RECOVERY            | Recovery and reconciliation                |
| COMPATIBILITY       | Historical interface requirements          |
| OBSERVABILITY       | Permitted diagnostics                      |
| TESTS               | Mandatory verification                     |
| ACCEPTANCE_CRITERIA | Completion requirements                    |
| FREEZE_CRITERIA     | Design approval requirements               |
| TRACEABILITY        | Requirement and evidence references        |

Non-applicable sections shall explicitly state their non-applicability.

### PART XLVIII — IMPLEMENTATION PLAN

### 114\. Dependency-first implementation sequence

| Phase | Deliverable                                           |
| ----- | ----------------------------------------------------- |
| 1     | Complete repository governance inspection             |
| 2     | Inspect gateway, runtime and application consumers    |
| 3     | Reconcile the existing local security contract        |
| 4     | Freeze administrative ownership boundaries            |
| 5     | Correct caller-stated administrative actor trust      |
| 6     | Protect mandatory security and financial capabilities |
| 7     | Establish regression tests                            |
| 8     | Administrative foundation and contracts               |
| 9     | Administrative scopes                                 |
| 10    | Capability registry reconciliation                    |
| 11    | Feature registry migration                            |
| 12    | Feature dependency graph                              |
| 13    | Typed configuration registry                          |
| 14    | Configuration ownership and validation                |
| 15    | Configuration inheritance and overrides               |
| 16    | Sensitive configuration protection                    |
| 17    | Rollout lifecycle and deterministic assignment        |
| 18    | Administrative and feature requests                   |
| 19    | Administrative change management                      |
| 20    | Deployment administration                             |
| 21    | Organisation, Book and user administration            |
| 22    | Service administration and actual health projections  |
| 23    | Release and maintenance coordination                  |
| 24    | Extension administration                              |
| 25    | Resource and quota configuration                      |
| 26    | Administrative scheduling                             |
| 27    | Bulk administration                                   |
| 28    | Administrative history and event semantics            |
| 29    | Persistence and concurrency                           |
| 30    | Offline administration                                |
| 31    | Recovery and failure isolation                        |
| 32    | Cross-component integration                           |
| 33    | Legacy migration and compatibility                    |
| 34    | Security and financial boundary verification          |
| 35    | Scalability and performance verification              |
| 36    | Complete individual implementation contracts          |
| 37    | Machine-readable contract reconciliation              |
| 38    | D4 design readiness assessment                        |

Critical trust and integrity weaknesses shall receive attention before optional architectural expansion.

No failing implementation or placeholder administrative success mechanism shall be accepted as completed functionality.

### PART XLIX — D4 READINESS AND ACCEPTANCE

### 115\. Design freeze checklist

### Administration design freeze requirements

Required evidence before D4 certification.

Complete applicable repository governance inspected

Existing administration source fully reconciled

Existing seed catalogue reconciled

Gateway and runtime consumers identified

Local security contract inspected

Administrative ownership boundaries approved

Authenticated actor evidence specified

Mandatory safeguards protected

Capability catalogue ownership reconciled

Configuration ownership established

Configuration inheritance specified

Rollout assignment specified

Administrative lifecycle state machines specified

Actual health observation contracts identified

Sensitive configuration protection specified

Book and tenancy integration reconciled

Monetisation integration reconciled

Ledger-core duplication prohibited

Persistence and transaction boundaries specified

Concurrency and idempotency specified

Offline administration specified

Recovery semantics specified

Legacy migration specified

Complete source tree approved

Every approved source file has a contract

Machine-readable contracts reconciled

Acceptance tests specified

All architectural blockers resolved

### 116\. Production acceptance requirements

| Area                       | Required evidence                                 |
| -------------------------- | ------------------------------------------------- |
| Administrative correctness | Valid operations produce intended outcomes        |
| Authentication             | Administrative actors are authoritative           |
| Authorisation              | Protected operations cannot bypass permissions    |
| Security                   | Mandatory protections remain enforced             |
| Financial integrity        | Admin cannot bypass ledger invariants             |
| Tenant isolation           | Cross-tenant administrative access prevented      |
| Configuration              | Validated, versioned and traceable                |
| Feature management         | Optional and mandatory capabilities distinguished |
| Rollouts                   | Deterministic, recoverable and controlled         |
| Health                     | Actual observations with freshness semantics      |
| Privacy                    | Sensitive configuration protected                 |
| History                    | Accurate actor and operation provenance           |
| Concurrency                | No silent administrative corruption               |
| Offline operation          | Honest freshness and authority limitations        |
| Recovery                   | Interrupted operations reconcile safely           |
| Compatibility              | Existing administrative records safely migrated   |
| Scalability                | Measured supported deployment characteristics     |
| Documentation              | Complete approved implementation contracts        |

D4 design readiness shall not itself be represented as production implementation readiness.

### PART L — FINAL ARCHITECTURE

### 117\. Consolidated administration architecture

### Vimbai Admin

Universal sovereign administrative control plane

Administrative foundation

Shared administrative semantics

Scopes

Explicit authority boundaries

Deployments

Independent installation management

Capabilities

Extensible capability registration

Features

Optional feature availability

Dependencies

Validated dependency resolution

Configuration

Typed, versioned settings

Inheritance

Scoped configuration resolution

Rollouts

Controlled feature introduction

Releases

Release coordination

Maintenance

Scoped operational maintenance

Services

Authoritative service administration

Resources

Approved resource configuration

Extensions

Controlled capability expansion

Requests

Administrative request lifecycle

Changes

Validated administrative intent

Bulk operations

Scalable administrative coordination

Health

Actual operational observations

History

Administrative evidence

Offline

Independent local administration

Recovery

Interrupted operation reconciliation

Compatibility

Existing implementation preservation

Authoritative application and component contracts

No competing security, identity, financial or runtime engines

Identity

Security

RBAC / ABAC

Tenancy

Books

Documents

Monetisation

Workflow

Automation

Runtime

Audit

Ledger-core

Ledger-services

Accounting

Database

Events

Offline-sync

Application

### 118\. Ultimate characteristics

The expanded Vimbai administration crate shall be:

Universal

Sovereign

Offline-first

Self-hostable

Federation-compatible

Privacy-first

Zero-trust integrated

Scope-aware

Book-aware

Extensible

Configuration-driven

Deterministic

Concurrent

Atomic where supported

Durable

Idempotent

Traceable

Recoverable

Resource-aware

Database-neutral

Backward-compatible

Internationalised

Accessible

Failure-isolated

Financially safe

Long-term maintainable

### 119\. Actual repository verification status

| Assessment                                 | Status                         |
| ------------------------------------------ | ------------------------------ |
| Existing crate location                    | Verified                       |
| Existing package manifest                  | Verified                       |
| Existing source inventory                  | Verified                       |
| Complete seed catalogue                    | Retrieved and inspected        |
| Existing administration source             | Retrieved in successive ranges |
| Public function inventory                  | Verified                       |
| Existing record kinds                      | Verified                       |
| Existing test names                        | Verified                       |
| Caller-stated actor behaviour              | Identified                     |
| Static service-health catalogue            | Identified                     |
| Existing configuration ownership concerns  | Identified                     |
| Complete line-by-line implementation audit | Pending                        |
| Complete repository governance inspection  | Pending                        |
| Gateway and runtime consumer inspection    | Pending                        |
| Local SECURITY_CONTRACT.md reconciliation  | Pending                        |
| Proposed expanded architecture             | Specified                      |
| Individual file-level contracts            | Pending                        |
| Machine-readable contract implementation   | Pending                        |
| Test execution                             | Not performed                  |
| Repository modifications                   | None                           |
| D4 certification                           | Not established                |

### Verification limitations

The repository was inspected at the pinned commit stated above. The administration source was retrieved across its full character range, but the inspection focused on documented behaviour, interfaces and test inventory rather than a completed line-by-line audit.

I also retrieved the opening portion of the repository's `AGENTS.md`. Its governance explicitly requires broader discovery before normative design freeze.

Your locally implemented `SECURITY_CONTRACT.md` was not available at the inspected GitHub path. Consequently, its exact interfaces still require reconciliation.

The proposed new directories, administrative lifecycle models and integration boundaries are architectural recommendations. They must be reconciled with existing authoritative components before implementation.

This document is therefore a comprehensive proposed master design targeting D4, not a certified D4 specification.

### 120\. Final governing principle

Vimbai shall retain its existing administration crate:

```text
rust/crates/platform/admin/
```

With its existing package:

```text
vimbai_service_admin
```

And its master documents:

```text
ADMIN-DESIGN.md
ADMIN-CONTRACT.md
```

Admin manages the administrative state of Vimbai. It does not own all of Vimbai.

Identity proves who is acting. Access-control determines permissions. Security establishes protective conditions. Tenancy establishes organisational boundaries. Books owns Book lifecycle. Monetisation determines commercial entitlements. Application coordinates execution. Ledger-core guarantees financial correctness.

The administration crate shall bring these capabilities together through authorised administrative operations without duplicating or weakening any of them.


## Candidate 121: source-bound reconciliation (NotRun)

Pinned evidence: [rust/crates/platform/admin/ADMIN-DESIGN.md](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/admin/ADMIN-DESIGN.md#L3993). Pinned master states Admin owns administrative state, not all Vimbai operations.

Reconciliation rule: An administrative descriptor or completed review is not owner execution evidence; archived Rev174 path count describes previous planned overlay, not qualified current implementation or full design verification.

File-specific proposed acceptance (NotRun): Synthetic request A has an administrative review record but no independent owner outcome record and request B has both. The view distinguishes A unknown and B reported, without initiating any operation or claiming feature tests ran.

Archived requirements retained below as proposed design, not runtime or coverage evidence.

### Rev174: Admin file-level implementation readiness

The pinned map contains 829 Rust paths. This overlay adds 827 scoped colocated contracts and preserves original source and design content. [Acceptance and compatibility](ADMIN-ACCEPTANCE-174.md) documents the qualified boundary; new acceptance is NotRun. Existing implementations stay unchanged. No source or workflow changed.
