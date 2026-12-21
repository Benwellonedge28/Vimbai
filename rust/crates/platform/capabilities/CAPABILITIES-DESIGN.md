Worked for 1m 2s

### Vimbai — Universal Capability Infrastructure

### Comprehensive design document for `platform/capabilities/`

The proposed `vimbai_capabilities` crate shall become Vimbai's authoritative platform foundation for discovering, describing, resolving, negotiating, validating and managing the operational availability of capabilities across the entire system.

Vimbai must be capable of expanding from an offline personal accounting application on a low-powered mobile device to a distributed financial infrastructure serving businesses, financial institutions, governments and international organisations.

Adding a new Book type, financial service, industry, language, jurisdiction, integration, device platform or deployment model must not require rewriting the entire capability infrastructure.

The fundamental architectural principle shall be:

One capability infrastructure. Extensible functionality. Independent domain authority. Context-aware availability. No duplication of Ledger Core or other authoritative components.

### PART I — REPOSITORY VERIFICATION

### 1\. Verified repository baseline

I accessed the actual Vimbai repository through the Repository Manager.

| Property                | Verified information                     |
| ----------------------- | ---------------------------------------- |
| Repository              | Benwellonedge28/Vimbai                   |
| Inspected commit        | 0c710e1e2dbb48493417d417ff6a12c3cfbcb1c6 |
| Proposed directory      | rust/crates/platform/capabilities/       |
| Proposed package        | vimbai_capabilities                      |
| Architectural layer     | Platform                                 |
| Implementation language | Safe Rust                                |
| Target design readiness | D4                                       |
| Proposed document       | CAPABILITIES-DESIGN.md                   |

The direct repository lookup confirmed that `platform/capabilities/` does not currently exist.

Therefore, this shall be a new specialist crate that consolidates applicable capability-related responsibilities already present elsewhere, rather than a replacement for existing financial services.

[View the inspected platform directory](https://github.com/Benwellonedge28/Vimbai/tree/0c710e1e2dbb48493417d417ff6a12c3cfbcb1c6/rust/crates/platform?utm_source=chatgpt.com).

### 2\. Existing platform structure

The complete platform inventory contains 117 entries across the following existing directories:

```text
rust/crates/platform/
├── access-control/
│   ├── ACCESS-CONTROL-DESIGN.md
│   ├── abac/
│   └── rbac/
├── admin/
├── alerts/
├── books/
├── cache/
├── documents/
├── events/
├── identity/
├── integrations/
├── intelligence/
├── monetization/
├── notifications/
├── offline-sync/
├── tenancy/
└── webhooks/
```

The proposed addition is:

```text
rust/crates/platform/
└── capabilities/
    ├── Cargo.toml
    ├── CAPABILITIES-DESIGN.md
    └── src/
```

The existing Books, Intelligence and Monetization directories contain design documents but do not yet contain independent Cargo manifests in this inventory.

Their proposed responsibilities must therefore be reconciled with Capabilities before implementation.

### 3\. Existing capability-related functionality

### 3.1 Flutter Book services catalogue

Verified file:

[`apps/flutter/lib/app/book_services_catalog.dart`](https://github.com/Benwellonedge28/Vimbai/blob/0c710e1e2dbb48493417d417ff6a12c3cfbcb1c6/apps/flutter/lib/app/book_services_catalog.dart?utm_source=chatgpt.com)

The existing source describes a catalogue associating services with five Book types:

* Personal.

* Household.

* Group.

* Business.

* Nonprofit.

The home screen uses this catalogue to determine which services fit the active Book.

This is an existing capability-discovery responsibility.

The proposed Capabilities crate shall centralise the authoritative operational capability description and resolution. Flutter shall retain ownership of navigation, widgets, icons and screen presentation.

The existing persisted Book identifiers must be reconciled with the proposed Community, Sole Trader, Company and other Book types rather than silently renamed.

### 3.2 Existing machine profile

I read the complete implementation of:

[`apps/flutter/lib/core/api/machine_profile.dart`](https://github.com/Benwellonedge28/Vimbai/blob/0c710e1e2dbb48493417d417ff6a12c3cfbcb1c6/apps/flutter/lib/core/api/machine_profile.dart?utm_source=chatgpt.com)

This file already addresses a significant capability problem: different machines may serve different portions of Vimbai.

The implementation contains:

```dart
class MachineProfile {
  const MachineProfile({
    required this.profile,
    required this.members,
  });

  final String profile;
  final Set<String> members;
}
```

It reads the machine profile and service prefixes from the `/health` response.

The existing implementation recognises that a machine may run only a core bookkeeping configuration rather than the entire system.

However, it also contains this fallback:

```dart
static const MachineProfile everything = MachineProfile(
  profile: 'full',
  members: <String>{},
);
```

An unexpected health response can result in the client assuming that everything is available.

The current implementation documents this as an intentional usability decision.

For the proposed capability architecture, this behaviour must be refined.

| Situation                      | Proposed resolution                |
| ------------------------------ | ---------------------------------- |
| Verified service availability  | Available                          |
| Verified unsupported service   | Unsupported                        |
| Machine unreachable            | Unknown or temporarily unavailable |
| Malformed discovery response   | Indeterminate                      |
| Expired capability evidence    | Stale                              |
| Missing dependency             | Blocked                            |
| Explicitly disabled capability | Disabled                           |

Unknown availability must not be interpreted as permission, entitlement or proof of operational readiness.

Legacy clients may retain advisory discovery behaviour during migration, but authoritative execution must never rely on that assumption.

### 3.3 Existing repository service catalogue

I also read the complete [`catalog/README.md`](https://github.com/Benwellonedge28/Vimbai/blob/0c710e1e2dbb48493417d417ff6a12c3cfbcb1c6/catalog/README.md?utm_source=chatgpt.com).

The existing catalogue is generated using:

```bash
cargo run -p xtask -- catalog
```

Its authoritative inputs are:

```text
gateway/go/config/services.json
catalog/ownership.json
```

Its generated outputs include:

```text
catalog/services/catalog.yaml
catalog/services/<domain>.yaml
```

Capabilities must not create another independently maintained service catalogue.

Instead, it shall consume service identities, ownership references and contract information from the existing authoritative sources.

### 3.4 Existing Books design

The opening sections of `platform/books/BOOKS-DESIGN.md` establish proposed Book infrastructure encompassing Book identity, lifecycle, configuration and capability activation.

The responsibility shall be separated as follows:

| Books                                         | Capabilities                                           |
| --------------------------------------------- | ------------------------------------------------------ |
| Owns Book identity                            | References Book identity                               |
| Owns Book lifecycle                           | Consumes lifecycle evidence                            |
| Owns Book configuration                       | Resolves configured capabilities                       |
| Owns Book type definitions                    | Resolves applicable capability profiles                |
| Records authorised Book configuration changes | Validates capability dependencies and activation plans |

Capabilities must not become another Book engine.

### 3.5 Existing Monetization design

The opening sections of `platform/monetization/MONETIZATION-DESIGN.md` establish a universal commercial engine with independently extensible Book profiles.

Monetization shall remain responsible for pricing, subscriptions, trials and commercial entitlements.

Capabilities shall consume entitlement evidence when determining whether a capability is operationally available in a particular context.

It shall not independently calculate subscription prices or create commercial entitlements.

### 4\. Existing dependency rules

The repository's `docs/architecture/dependency-rules.md` establishes Rule R4:

Platform crates may depend on common, kernel, platform and adapter components, subject to the enforced architectural boundaries.

Platform crates must not absorb business-domain rules.

Consequently, Capabilities shall not directly import every financial domain to discover its features.

Application composition and runtime registration shall provide domain capability descriptors through published contracts.

The existing XTASK boundary gate shall remain authoritative:

```bash
cargo run -p xtask -- boundaries
```

### PART II — FUNDAMENTAL CAPABILITY ARCHITECTURE

### 5\. What constitutes a capability?

A capability is a stable, identifiable description of something Vimbai can provide under specified conditions.

A capability may represent an operation, service, supported standard, execution mode, integration, resource, data package or functional extension.

| Capability category | Examples                                   |
| ------------------- | ------------------------------------------ |
| Financial           | Journal posting, financial statements      |
| Accounting          | Accruals, reconciliation, consolidation    |
| Business            | Invoicing, inventory, payroll              |
| Industry            | Transport, agriculture, manufacturing      |
| Analytical          | Forecasting, financial ratios              |
| Intelligence        | Deterministic recommendations              |
| Multimodal          | Document recognition, streaming capture    |
| Linguistic          | Language packs, localised reports          |
| Regulatory          | Jurisdiction-specific reporting support    |
| Deployment          | Offline, self-hosted, federated            |
| Device              | Camera, biometric authentication, printing |
| Integration         | External accounting system connectivity    |
| Storage             | Supported database or persistence backend  |
| Interoperability    | Import and export formats                  |
| Security            | Availability of authentication mechanisms  |
| Collaboration       | Shared Book operations                     |
| Enterprise          | Multi-organisation operation               |

The capability descriptor identifies and describes the functionality. Its implementation remains within the owning component.

### 6\. Architectural model

Book profiles

Service catalogue

Runtime providers

Domain descriptors

Commercial entitlements

Security evidence

Device capabilities

Installed capability packs

### Vimbai Capabilities

Discovery · Registration · Resolution · Dependencies · Negotiation · Lifecycle · Compatibility

Application orchestration

Local runtime

API server

Flutter applications

Distributed nodes

External consumers

### Independent authoritative components

Ledger Core · Accounting · Security · Identity · Tenancy · Other domains

### 7\. Fundamental distinctions

The crate must distinguish several questions that are frequently confused.

| Question                                       | Authoritative responsibility           |
| ---------------------------------------------- | -------------------------------------- |
| Does the capability exist?                     | Capability registry                    |
| Is its implementation installed?               | Provider and deployment evidence       |
| Does it apply to this Book?                    | Book profile and capability resolution |
| Is it enabled?                                 | Applicable configuration authority     |
| Is the user commercially entitled?             | Monetization                           |
| Is the user authorised?                        | Access Control and Security            |
| Is the device capable of executing it?         | Device and runtime evidence            |
| Is it currently operational?                   | Runtime and health evidence            |
| Can the requested financial operation succeed? | Owning financial component             |

A capability being installed does not mean it is enabled.

A capability being enabled does not mean the user is authorised.

A user being authorised does not mean the operation satisfies accounting or ledger invariants.

### PART III — RESPONSIBILITY BOUNDARIES

### 8\. Non-duplication matrix

| Component            | Existing or proposed authority    | Capabilities responsibility                |
| -------------------- | --------------------------------- | ------------------------------------------ |
| Ledger Core          | Posting integrity                 | Describe posting availability              |
| Ledger Services      | Ledger reading and reconciliation | Describe available ledger services         |
| Accounting           | Accounting semantics              | Register accounting capabilities           |
| Books                | Book identity and lifecycle       | Resolve applicable functionality           |
| Tenancy              | Organisation and Book ownership   | Consume scope evidence                     |
| Identity             | Authentication and identity       | Consume verified identity context          |
| RBAC                 | Role-based permissions            | Consume authorisation evidence             |
| ABAC                 | Attribute-based decisions         | Consume policy outcomes                    |
| Security             | Zero-trust enforcement            | Consume security decisions                 |
| Monetization         | Commercial entitlements           | Resolve entitlement prerequisites          |
| Runtime              | Execution and scheduling          | Consume execution readiness                |
| Database adapter     | Persistence and transactions      | Describe supported storage capabilities    |
| Cache                | Shared caching                    | Cache reconstructable capability results   |
| Events               | Event delivery                    | Publish capability lifecycle events        |
| Offline Sync         | Replication and synchronisation   | Describe offline availability              |
| Integrations         | External connectivity             | Register integration capabilities          |
| Internationalisation | Linguistic infrastructure         | Register language and locale availability  |
| Documents            | Document lifecycle                | Register document capabilities             |
| Intelligence         | Analysis and recommendations      | Register intelligence capabilities         |
| Multimodal           | Recognition and capture           | Register recognition capabilities          |
| Admin                | Administrative operations         | Expose capability administration contracts |
| Notifications        | Message delivery                  | Request lifecycle notifications            |
| Alerts               | Alert evaluation                  | Supply capability health evidence          |
| Catalogue            | Service identity and ownership    | Reference existing catalogue entries       |
| Contracts            | Versioned interfaces              | Reference applicable contract versions     |
| XTASK                | Repository engineering gates      | Invoke capability verification             |
| Flutter              | User experience                   | Present resolved capabilities              |

### 9\. Prohibited responsibilities

Capabilities shall not implement financial posting, monetary arithmetic, taxation, actuarial calculations, accounting rules, authentication, subscription billing, database engines, distributed schedulers, network replication, cryptographic primitives, general-purpose plugin execution or operating-system device drivers.

It shall not establish a competing service catalogue, security authority, entitlement engine or Book lifecycle manager.

### PART IV — COMPLETE PROPOSED DIRECTORY STRUCTURE

### 10\. Master directory

```text
rust/crates/platform/capabilities/
├── Cargo.toml
├── README.md
├── AGENTS.md
├── CAPABILITIES-DESIGN.md
├── CAPABILITIES-CONTRACT.md
├── RESPONSIBILITY-BOUNDARIES.md
├── AUTHORITY-MATRIX.md
├── DEPENDENCY-POLICY.md
├── CAPABILITY-MODEL.md
├── CAPABILITY-PACKS.md
├── PROVIDER-CONTRACT.md
├── ACTIVATION-POLICY.md
├── LIFECYCLE-POLICY.md
├── OFFLINE-POLICY.md
├── SECURITY.md
├── PRIVACY.md
├── COMPATIBILITY.md
├── PERFORMANCE.md
├── VERIFICATION.md
├── IMPLEMENTATION-STATUS.md
├── CHANGELOG.md
│
├── src/
│   ├── lib.rs
│   ├── foundation/
│   ├── identifiers/
│   ├── descriptors/
│   ├── classification/
│   ├── registry/
│   ├── discovery/
│   ├── providers/
│   ├── profiles/
│   ├── context/
│   ├── evidence/
│   ├── resolution/
│   ├── dependencies/
│   ├── compatibility/
│   ├── negotiation/
│   ├── availability/
│   ├── configuration/
│   ├── activation/
│   ├── lifecycle/
│   ├── packs/
│   ├── extensions/
│   ├── entitlements/
│   ├── authorisation/
│   ├── execution/
│   ├── devices/
│   ├── deployment/
│   ├── resources/
│   ├── offline/
│   ├── distributed/
│   ├── federation/
│   ├── concurrency/
│   ├── resilience/
│   ├── versioning/
│   ├── migration/
│   ├── persistence/
│   ├── events/
│   ├── presentation/
│   ├── administration/
│   ├── security/
│   ├── privacy/
│   ├── diagnostics/
│   ├── performance/
│   ├── validation/
│   └── verification/
│
├── schemas/
│   ├── descriptors/
│   ├── providers/
│   ├── profiles/
│   ├── manifests/
│   ├── evidence/
│   ├── resolution/
│   └── lifecycle/
│
├── data/
│   ├── bootstrap/
│   ├── classifications/
│   ├── generated/
│   └── provenance/
│
├── tests/
│   ├── unit/
│   ├── integration/
│   ├── conformance/
│   ├── dependency/
│   ├── lifecycle/
│   ├── security/
│   ├── concurrency/
│   ├── distributed/
│   ├── offline/
│   ├── resilience/
│   ├── compatibility/
│   ├── property/
│   └── regression/
│
├── fixtures/
├── benches/
├── examples/
├── verification/
├── evidence/
└── docs/
```

This is the proposed target structure. Files shall be created when their responsibilities are implemented, not as empty placeholders.

### PART V — FOUNDATION INFRASTRUCTURE

### 11\. Foundation directory

```text
src/foundation/
├── mod.rs
├── types.rs
├── errors.rs
├── result.rs
├── invariants.rs
├── policies.rs
├── limits.rs
├── metadata.rs
├── provenance.rs
├── traits.rs
└── contracts/
    ├── mod.rs
    ├── descriptor.rs
    ├── registry.rs
    ├── provider.rs
    ├── profile.rs
    ├── evidence.rs
    ├── resolution.rs
    ├── activation.rs
    ├── lifecycle.rs
    └── persistence.rs
```

### 12\. Fundamental types

| Proposed type        | Purpose                              |
| -------------------- | ------------------------------------ |
| CapabilityId         | Stable capability identity           |
| CapabilityVersion    | Version of a capability contract     |
| CapabilityDescriptor | Declarative capability definition    |
| ProviderId           | Identity of an implementing provider |
| ProviderDescriptor   | Description of an implementation     |
| CapabilityProfile    | Contextual capability configuration  |
| CapabilityContext    | Immutable resolution context         |
| CapabilityEvidence   | Authoritative prerequisite evidence  |
| CapabilityDependency | Dependency relationship              |
| CapabilitySnapshot   | Versioned registry view              |
| CapabilityDecision   | Resolved availability outcome        |
| CapabilityPackId     | Capability package identity          |
| ActivationPlan       | Validated activation proposal        |
| ResolutionTrace      | Explanation of a resolution outcome  |
| RegistryRevision     | Registry concurrency version         |
| CompatibilityReport  | Version and environment assessment   |

Existing common identifiers shall be reused wherever their contracts are suitable.

### 13\. Error architecture

Errors must distinguish unknown capabilities, invalid descriptors, missing providers, incompatible versions, unresolved dependencies, conflicting capabilities, cyclic dependencies, stale evidence, missing entitlements, denied authorisation, insufficient resources, failed activation, interrupted installation and indeterminate operation outcomes.

Errors shall have stable machine-readable codes and structured arguments.

Internationalisation shall provide translated presentation.

### PART VI — CAPABILITY IDENTIFIERS

### 14\. Identifiers directory

```text
src/identifiers/
├── mod.rs
├── capability.rs
├── provider.rs
├── profile.rs
├── pack.rs
├── namespace.rs
├── version.rs
├── revision.rs
├── scope_reference.rs
├── aliases.rs
├── deprecated.rs
└── validation.rs
```

### 15\. Proposed identifier conventions

```text
accounting.journal.post
accounting.statement.balance_sheet
accounting.statement.income
accounting.statement.cash_flow

budgeting.budget.create
assets.depreciation.calculate
inventory.stock.adjust

transport.fleet.manage
transport.trip.costing

multimodal.document.recognise
multimodal.capture.stream

internationalisation.locale.resolve
internationalisation.language.shona

runtime.execution.offline
runtime.execution.federated

integration.accounting.import
documents.invoice.render
```

These are illustrative identifiers, not verified existing service registrations.

The final identifiers shall be reconciled with existing service IDs, routes, ownership metadata and contracts.

Renaming a capability must not silently invalidate persisted configurations.

### PART VII — CAPABILITY DESCRIPTORS

### 16\. Descriptors directory

```text
src/descriptors/
├── mod.rs
├── descriptor.rs
├── builder.rs
├── ownership.rs
├── classification.rs
├── contracts.rs
├── operations.rs
├── prerequisites.rs
├── supported_modes.rs
├── lifecycle.rs
├── data_requirements.rs
├── side_effects.rs
├── presentation.rs
├── compatibility.rs
├── provenance.rs
└── validation/
    ├── mod.rs
    ├── required_fields.rs
    ├── ownership.rs
    ├── references.rs
    └── consistency.rs
```

### 17\. Descriptor contents

A capability descriptor shall contain the following information where applicable.

| Field                      | Responsibility                               |
| -------------------------- | -------------------------------------------- |
| Identity                   | Stable capability identifier                 |
| Version                    | Contract compatibility                       |
| Owner                      | Authoritative component reference            |
| Contract reference         | Published operation interface                |
| Classification             | Functional category                          |
| Dependencies               | Required and optional capabilities           |
| Execution modes            | Supported deployment configurations          |
| Resource requirements      | Runtime resource prerequisites               |
| Data requirements          | Required reference data or schemas           |
| Security requirements      | References to applicable policies            |
| Entitlement reference      | Applicable commercial prerequisite           |
| Lifecycle state            | Supported, deprecated or withdrawn           |
| Presentation references    | Message and terminology identifiers          |
| Side-effect classification | Read-only, state-changing or external effect |
| Provenance                 | Descriptor origin and version                |

Descriptors shall be declarative.

They must not contain arbitrary executable code or embedded financial algorithms.

### 18\. Illustrative capability manifest

```json
{
  "schema_version": "1.0",
  "id": "accounting.journal.post",
  "version": "1.0.0",
  "owner_ref": "accounting",
  "contract_ref": "accounting.journal.post",
  "dependencies": [
    {
      "capability": "ledger.posting",
      "requirement": "required"
    }
  ],
  "execution_modes": [
    "local",
    "self_hosted",
    "managed"
  ],
  "side_effect": "financial_state_change",
  "authorisation_required": true,
  "presentation": {
    "name_key": "capability.accounting.journal.post"
  }
}
```

This illustrates a proposed schema. The identifiers and contract references require reconciliation with the repository before adoption.

### PART VIII — CLASSIFICATION INFRASTRUCTURE

### 19\. Classification directory

```text
src/classification/
├── mod.rs
├── category.rs
├── hierarchy.rs
├── tags.rs
├── relationships.rs
├── operation_kind.rs
├── side_effect_kind.rs
├── criticality.rs
├── extensibility.rs
└── validation.rs
```

### 20\. Capability classification

Capabilities shall support extensible classifications such as:

| Classification    | Scope                                |
| ----------------- | ------------------------------------ |
| Foundational      | Common system prerequisites          |
| Financial         | Financial domain operations          |
| Operational       | Business operations                  |
| Industry-specific | Sector-specific functionality        |
| Infrastructure    | Deployment and execution             |
| Data              | Import, export and reference data    |
| Presentation      | Language and document representation |
| Integration       | External systems                     |
| Collaboration     | Multi-user functionality             |
| Administrative    | System administration                |
| Security-related  | Supported security mechanisms        |

These classifications describe capabilities, not financial account classifications.

The common Classification foundation shall retain ownership of its own semantic classification infrastructure.

### PART IX — CAPABILITY REGISTRY

### 21\. Registry directory

```text
src/registry/
├── mod.rs
├── registry.rs
├── registration.rs
├── deregistration.rs
├── lookup.rs
├── enumeration.rs
├── snapshots.rs
├── revisions.rs
├── ownership.rs
├── aliases.rs
├── indexing/
│   ├── mod.rs
│   ├── by_identifier.rs
│   ├── by_owner.rs
│   ├── by_provider.rs
│   ├── by_category.rs
│   └── by_version.rs
├── conflicts/
│   ├── mod.rs
│   ├── duplicate_identity.rs
│   ├── ownership_conflict.rs
│   └── version_conflict.rs
└── validation/
    ├── mod.rs
    ├── registration.rs
    └── integrity.rs
```

### 22\. Registry responsibilities

The registry shall maintain a consistent operational view of capability descriptors and providers.

It shall support dynamic registration, deterministic lookup, versioned snapshots, ownership validation, duplicate detection, pagination and controlled retirement.

It shall not duplicate the existing repository catalogue.

| Existing catalogue            | Capability registry                          |
| ----------------------------- | -------------------------------------------- |
| Describes service estate      | Describes operational capabilities           |
| Generated repository metadata | Runtime-resolved metadata                    |
| Identifies service ownership  | References authoritative ownership           |
| Describes gateway routing     | Describes capability availability            |
| Checked through XTASK         | Validated during registration and resolution |

The registry must be reconstructable from approved descriptors and provider evidence.

### PART X — CAPABILITY DISCOVERY

### 23\. Discovery directory

```text
src/discovery/
├── mod.rs
├── request.rs
├── response.rs
├── discovery_context.rs
├── discovery_snapshot.rs
├── local.rs
├── remote.rs
├── cached.rs
├── provider_discovery.rs
├── machine_profiles.rs
├── contract_discovery.rs
├── capability_filter.rs
├── freshness.rs
├── provenance.rs
└── compatibility/
    ├── mod.rs
    ├── legacy_health.rs
    └── legacy_service_prefixes.rs
```

### 24\. Discovery architecture

Discovery shall answer what a particular machine, deployment, node or provider can support.

It must distinguish declared support from verified operational availability.

Read registered capability descriptors

Obtain provider and deployment evidence

Validate supported contracts and versions

Evaluate freshness and operational state

Filter discovery results for the caller

Return versioned capability snapshot

Transport, authentication and network discovery mechanisms shall remain with existing runtime and integration components.

### PART XI — CAPABILITY PROVIDERS

### 25\. Providers directory

```text
src/providers/
├── mod.rs
├── provider.rs
├── descriptor.rs
├── registration.rs
├── binding.rs
├── selection.rs
├── precedence.rs
├── health_evidence.rs
├── compatibility.rs
├── lifecycle.rs
├── local/
│   ├── mod.rs
│   ├── compiled.rs
│   ├── embedded.rs
│   └── supplied.rs
├── remote/
│   ├── mod.rs
│   ├── endpoint_reference.rs
│   ├── contract_evidence.rs
│   └── availability.rs
├── composite/
│   ├── mod.rs
│   ├── selection.rs
│   └── fallback_policy.rs
└── validation/
    ├── mod.rs
    ├── ownership.rs
    ├── trust_evidence.rs
    └── compatibility.rs
```

### 26\. Provider model

One capability may have multiple approved implementations.

For example, document recognition could be available through a local recognition provider or an explicitly authorised remote provider.

The Capabilities crate shall determine which providers satisfy the requested constraints.

It shall not execute recognition algorithms itself.

A local-only operation must never silently fall back to a remote provider.

Provider substitution must preserve required contract semantics, privacy constraints and security requirements.

### PART XII — UNIVERSAL CAPABILITY PROFILES

### 27\. Profiles directory

```text
src/profiles/
├── mod.rs
├── definition.rs
├── registry.rs
├── inheritance.rs
├── composition.rs
├── overrides.rs
├── precedence.rs
├── compatibility.rs
├── book/
│   ├── mod.rs
│   ├── contract.rs
│   ├── binding.rs
│   └── resolution.rs
├── industry/
│   ├── mod.rs
│   ├── contract.rs
│   └── composition.rs
├── organisation/
│   ├── mod.rs
│   ├── contract.rs
│   └── resolution.rs
├── deployment/
│   ├── mod.rs
│   ├── contract.rs
│   └── resolution.rs
├── device/
│   ├── mod.rs
│   ├── contract.rs
│   └── resolution.rs
└── validation/
    ├── mod.rs
    ├── references.rs
    ├── inheritance.rs
    └── conflicts.rs
```

### 28\. Book capability profiles

### Universal Capability Engine

Independent of concrete Book types

### Versioned Book profile contract

Personal

Independent profile

Household

Independent profile

Community

Independent profile

Sole Trader

Independent profile

Company

Independent profile

Partnership

Independent profile

Nonprofit

Independent profile

Government

Independent profile

Financial Institution

Independent profile

Future Book Types

Independent profile

The concrete Book profiles shall originate from their authoritative Book definitions.

The capability engine shall not contain a hardcoded exhaustive enumeration of all possible Book types.

Adding a Book shall require registering its profile and applicable capability references, rather than rewriting the engine.

### 29\. Industry profiles

Industry profiles may compose capabilities for transport, agriculture, retail, wholesale, manufacturing, construction, mining, healthcare, education, insurance, banking, hospitality, professional services and other sectors.

For example, a transport operator may require:

| Capability group | Applicable functionality         |
| ---------------- | -------------------------------- |
| Accounting       | Journals and statements          |
| Assets           | Vehicles and depreciation        |
| Transport        | Fleet and trip operations        |
| Costing          | Fuel, maintenance and trip costs |
| Payroll          | Employee compensation            |
| Catalogue        | Transport services               |
| Invoicing        | Customer billing                 |
| Receivables      | Outstanding customer balances    |
| Analytics        | Operational performance          |
| Compliance       | Applicable regulatory records    |

Each domain shall continue to own its operations.

The industry profile merely composes their capability references.

### PART XIII — CONTEXT AND EVIDENCE

### 30\. Context directory

```text
src/context/
├── mod.rs
├── capability_context.rs
├── caller_reference.rs
├── book_reference.rs
├── organisation_reference.rs
├── deployment_reference.rs
├── device_reference.rs
├── node_reference.rs
├── jurisdiction_reference.rs
├── execution_mode.rs
├── requested_operation.rs
├── configuration_revision.rs
└── validation.rs
```

### 31\. Evidence directory

```text
src/evidence/
├── mod.rs
├── evidence.rs
├── source.rs
├── issuer.rs
├── provenance.rs
├── freshness.rs
├── scope.rs
├── verification_status.rs
├── identity.rs
├── tenancy.rs
├── authorisation.rs
├── entitlement.rs
├── runtime.rs
├── device.rs
├── resource.rs
├── provider.rs
├── configuration.rs
└── validation/
    ├── mod.rs
    ├── issuer_binding.rs
    ├── scope_binding.rs
    ├── expiry.rs
    └── consistency.rs
```

### 32\. Evidence requirements

Capability resolution shall consume evidence supplied by the appropriate authorities.

A client-provided claim that a user is an administrator, that a subscription is active or that a security requirement has been satisfied must not become trusted evidence merely because it appears in a capability request.

Evidence shall be bound to the applicable caller, Book, organisation, operation, provider and validity period.

The crate shall consume verified cryptographic evidence through approved security interfaces rather than implementing another cryptographic trust infrastructure.

### PART XIV — CAPABILITY RESOLUTION

### 33\. Resolution directory

```text
src/resolution/
├── mod.rs
├── resolver.rs
├── request.rs
├── decision.rs
├── decision_reason.rs
├── resolution_trace.rs
├── precedence.rs
├── aggregation.rs
├── snapshot.rs
├── evaluation/
│   ├── mod.rs
│   ├── registration.rs
│   ├── applicability.rs
│   ├── configuration.rs
│   ├── provider.rs
│   ├── dependencies.rs
│   ├── compatibility.rs
│   ├── resources.rs
│   ├── entitlement.rs
│   ├── authorisation.rs
│   ├── operational_state.rs
│   └── evidence_freshness.rs
└── explanation/
    ├── mod.rs
    ├── reason_codes.rs
    ├── missing_requirements.rs
    └── remediation_references.rs
```

### 34\. Resolution semantics

A capability shall be considered operationally eligible only when all mandatory prerequisites have been satisfied.

Conceptually:

E=R\\land B\\land C\\land P\\land D\\land V\\land H

Where:

| Symbol | Meaning                              |
| ------ | ------------------------------------ |
|        | Registered capability                |
|        | Applicable Book or operation context |
|        | Enabled configuration                |
|        | Compatible provider                  |
|        | Satisfied dependencies               |
|        | Valid applicable evidence            |
|        | Sufficient operational readiness     |

Commercial entitlement and security decisions remain independently evaluated by their authoritative components.

The real implementation must preserve unknown, denied, expired and not-applicable outcomes rather than reducing every condition to a Boolean.

### 35\. Interactive capability-resolution demonstration

### Capability eligibility simulator

Illustrative prerequisite resolution, not an existing Vimbai implementation.

Capability registered

SatisfiedUnknownBlocked

Applicable to selected Book

SatisfiedUnknownBlocked

Configuration enabled

SatisfiedUnknownBlocked

Compatible provider available

SatisfiedUnknownBlocked

Dependencies satisfied

SatisfiedUnknownBlocked

Commercial entitlement satisfied

SatisfiedUnknownBlocked

Security authorisation satisfied

SatisfiedUnknownBlocked

Runtime operational

SatisfiedUnknownBlocked

Resolved outcome

### Eligible

All illustrated prerequisites satisfied. The owning component must still validate the requested operation.

Reset

### 36\. Capability outcomes

| Outcome                    | Meaning                                          |
| -------------------------- | ------------------------------------------------ |
| Available                  | Applicable operational prerequisites satisfied   |
| Available with obligations | Additional authoritative obligations apply       |
| Disabled                   | Configuration explicitly disables capability     |
| Not applicable             | Capability does not apply to context             |
| Unsupported                | Required implementation is unavailable           |
| Dependency blocked         | Mandatory dependency is missing                  |
| Incompatible               | Required versions or contracts conflict          |
| Entitlement required       | Commercial prerequisite unsatisfied              |
| Authorisation denied       | Authoritative security decision denies operation |
| Approval required          | Applicable approval remains outstanding          |
| Step-up required           | Additional authentication evidence required      |
| Temporarily unavailable    | Operational interruption                         |
| Degraded                   | Explicitly supported reduced functionality       |
| Stale                      | Evidence requires refresh                        |
| Indeterminate              | Availability cannot safely be established        |
| Retired                    | Capability is no longer supported                |

The crate shall preserve the underlying reason and authority for each outcome.

### PART XV — DEPENDENCY INFRASTRUCTURE

### 37\. Dependencies directory

```text
src/dependencies/
├── mod.rs
├── dependency.rs
├── requirement.rs
├── relationship.rs
├── graph.rs
├── graph_builder.rs
├── resolution.rs
├── topological_order.rs
├── cycle_detection.rs
├── transitive_dependencies.rs
├── reverse_dependencies.rs
├── alternatives.rs
├── optional.rs
├── conflicts.rs
├── version_constraints.rs
├── impact_analysis.rs
├── activation_order.rs
├── deactivation_order.rs
└── validation.rs
```

### 38\. Dependency model

Illustrative capability dependency graph, not the Rust compilation dependency graph.

Dependencies may be required, optional, alternative, conditional, version-constrained or mutually exclusive.

The resolver shall detect cycles and incompatible constraints before activation.

A capability dependency graph must not be confused with the Cargo crate dependency graph.

### PART XVI — COMPATIBILITY AND NEGOTIATION

### 39\. Compatibility directory

```text
src/compatibility/
├── mod.rs
├── assessment.rs
├── report.rs
├── version.rs
├── contract.rs
├── schema.rs
├── provider.rs
├── platform.rs
├── deployment.rs
├── storage_requirements.rs
├── reference_data.rs
├── backward.rs
├── forward.rs
├── breaking_changes.rs
└── legacy/
    ├── mod.rs
    ├── machine_profiles.rs
    ├── service_prefixes.rs
    └── book_catalogue.rs
```

### 40\. Negotiation directory

```text
src/negotiation/
├── mod.rs
├── request.rs
├── offer.rs
├── selection.rs
├── agreement.rs
├── supported_versions.rs
├── required_capabilities.rs
├── optional_capabilities.rs
├── constraints.rs
├── rejection.rs
├── downgrade_protection.rs
└── validation.rs
```

### 41\. Capability negotiation

A client and a server shall be capable of establishing a compatible capability contract before attempting an operation.

Negotiation shall consider supported versions, required capabilities, optional extensions, security requirements, execution modes and provider limitations.

A compatibility downgrade must never silently remove a mandatory security or financial integrity requirement.

### PART XVII — CONFIGURATION AND AVAILABILITY

### 42\. Configuration directory

```text
src/configuration/
├── mod.rs
├── configuration.rs
├── revision.rs
├── defaults.rs
├── scope.rs
├── overrides.rs
├── inheritance.rs
├── precedence.rs
├── effective_configuration.rs
├── feature_flags/
│   ├── mod.rs
│   ├── definition.rs
│   ├── evaluation.rs
│   ├── rollout.rs
│   └── expiry.rs
└── validation/
    ├── mod.rs
    ├── scope.rs
    ├── conflicts.rs
    └── required_capabilities.rs
```

### 43\. Availability directory

```text
src/availability/
├── mod.rs
├── state.rs
├── assessment.rs
├── freshness.rs
├── operational.rs
├── degraded.rs
├── maintenance.rs
├── temporary_failure.rs
├── unsupported.rs
├── unknown.rs
└── transition.rs
```

### 44\. Feature flags

Feature flags may control approved staged releases, experimental functionality, provider selection and deployment-specific configuration.

Feature flags must never bypass Ledger Core validation, security decisions, financial invariants or data protection.

An emergency disable operation may prevent new operations, but must not erase financial records or prevent necessary recovery procedures.

### PART XVIII — ACTIVATION INFRASTRUCTURE

### 45\. Activation directory

```text
src/activation/
├── mod.rs
├── request.rs
├── plan.rs
├── planner.rs
├── prerequisites.rs
├── dependency_order.rs
├── compatibility_check.rs
├── authorisation_reference.rs
├── approval_reference.rs
├── impact_assessment.rs
├── execution_contract.rs
├── result.rs
├── reconciliation.rs
├── rollback_plan.rs
└── deactivation/
    ├── mod.rs
    ├── request.rs
    ├── dependent_capabilities.rs
    ├── retention_requirements.rs
    └── plan.rs
```

### 46\. Activation lifecycle

Activation requested

Resolve capability and dependencies

Validate context and compatibility

Obtain authoritative approvals

Prepare activation plan

Execute through owning components

Verify resulting state

Publish activated revision

Activation shall be idempotent and recoverable.

If activation requires changes across multiple independent components, application orchestration shall coordinate the operation.

Capabilities shall not falsely claim distributed atomicity across systems that cannot participate in one transaction.

### PART XIX — CAPABILITY LIFECYCLE

### 47\. Lifecycle directory

```text
src/lifecycle/
├── mod.rs
├── state.rs
├── transition.rs
├── registration.rs
├── installation_reference.rs
├── validation.rs
├── activation.rs
├── suspension.rs
├── deactivation.rs
├── retirement.rs
├── removal.rs
├── quarantine.rs
├── reconciliation.rs
├── recovery.rs
└── history.rs
```

### 48\. Lifecycle states

Conceptual lifecycle. Actual transitions shall be explicitly validated.

Installation state, activation state, operational health, entitlement and authorisation shall remain separate dimensions.

A suspended capability may remain installed. An active capability may become temporarily unavailable.

### PART XX — UNIVERSAL CAPABILITY PACKS

### 49\. Capability pack architecture

A capability pack shall be a versioned, independently verifiable collection of approved capability descriptors, configuration, reference data and implementation references.

It shall allow Vimbai to expand without requiring every installation to carry every possible resource.

```text
src/packs/
├── mod.rs
├── identifier.rs
├── manifest.rs
├── descriptor.rs
├── contents.rs
├── dependencies.rs
├── compatibility.rs
├── provenance.rs
├── ownership.rs
├── distribution_reference.rs
├── installation/
│   ├── mod.rs
│   ├── request.rs
│   ├── plan.rs
│   ├── staging.rs
│   ├── validation.rs
│   ├── commit_contract.rs
│   └── reconciliation.rs
├── activation/
│   ├── mod.rs
│   ├── profile_binding.rs
│   └── activation_plan.rs
├── updates/
│   ├── mod.rs
│   ├── compatibility.rs
│   ├── upgrade_plan.rs
│   └── rollback_plan.rs
├── removal/
│   ├── mod.rs
│   ├── dependency_check.rs
│   ├── retention.rs
│   └── removal_plan.rs
└── verification/
    ├── mod.rs
    ├── manifest_validation.rs
    ├── integrity_evidence.rs
    ├── signature_evidence.rs
    └── compatibility_report.rs
```

### 50\. Pack categories

| Pack category             | Possible contents                                 |
| ------------------------- | ------------------------------------------------- |
| Book pack                 | Book capability profile                           |
| Industry pack             | Industry capability composition                   |
| Language pack             | Approved linguistic resources                     |
| Jurisdiction pack         | References to jurisdiction-specific resources     |
| Accounting framework pack | References to supported framework implementations |
| Integration pack          | Provider and connector descriptors                |
| Document pack             | Approved document templates                       |
| Reference-data pack       | Versioned datasets                                |
| Analytics pack            | References to analytical functionality            |
| Device pack               | Supported device integration metadata             |

A pack shall not introduce a second implementation of an existing authoritative component.

### 51\. Pack security and execution

Capability packs shall initially support declarative resources and references to approved compiled implementations.

Arbitrary downloaded native libraries, unrestricted scripts and unverified executable plugins shall not be permitted by default.

If executable extensions are introduced later, they shall require an approved runtime isolation architecture, explicit trust policies, constrained host interfaces and platform-specific distribution compliance.

Capabilities shall manage their metadata and eligibility, not implement a sandbox or dynamic execution engine.

### 52\. Pack installation requirements

Pack installation must validate the manifest, ownership, dependencies, compatibility, declared resource requirements, integrity evidence and applicable trust evidence before activation.

Interrupted installation shall be recoverable.

An invalid or partially installed pack must not become active.

Removing a pack shall never delete authoritative financial records that were created while it was active.

### PART XXI — EXTENSIBILITY INFRASTRUCTURE

### 53\. Extensions directory

```text
src/extensions/
├── mod.rs
├── extension.rs
├── extension_point.rs
├── contract.rs
├── registration.rs
├── namespace.rs
├── ownership.rs
├── compatibility.rs
├── trust_requirements.rs
├── lifecycle.rs
└── validation.rs
```

### 54\. Adding another capability

The process shall ordinarily involve registering a descriptor, identifying its owner, declaring its dependencies, binding an approved provider, associating applicable profiles and verifying compatibility.

The existing capability resolver shall remain unchanged unless the new capability requires a genuinely new resolution mechanism.

This is essential for long-term maintainability.

### PART XXII — COMMERCIAL ENTITLEMENTS

### 55\. Entitlements directory

```text
src/entitlements/
├── mod.rs
├── requirement.rs
├── evidence.rs
├── entitlement_reference.rs
├── scope.rs
├── freshness.rs
├── resolution.rs
├── unavailable.rs
├── expired.rs
├── offline_evidence.rs
└── explanation.rs
```

### 56\. Monetization integration

Monetization shall determine commercial entitlements.

Capabilities shall consume the resulting evidence.

For example, under the previously established Personal Book policy:

| Capability             | Personal Basic                     | Applicable paid profile            |
| ---------------------- | ---------------------------------- | ---------------------------------- |
| Core bookkeeping       | Available subject to prerequisites | Available subject to prerequisites |
| Budgeting              | Not commercially entitled          | Depends on configured entitlement  |
| Financial analysis     | Not commercially entitled          | Depends on configured entitlement  |
| Managed cloud services | Not included                       | Depends on configured entitlement  |
| Managed storage        | Not included                       | Depends on configured entitlement  |

The capability engine must not hardcode subscription prices, trial periods or commercial tier allocations.

Those policies shall remain independently configurable within Monetization.

Expired commercial entitlements must not destroy existing financial data. Read, export, retention and recovery behaviour must follow approved product and legal policies.

### PART XXIII — AUTHORISATION BOUNDARIES

### 57\. Authorisation directory

```text
src/authorisation/
├── mod.rs
├── requirement.rs
├── decision_reference.rs
├── evidence.rs
├── obligations.rs
├── approval_reference.rs
├── step_up_reference.rs
├── freshness.rs
├── scope_binding.rs
├── resolution.rs
└── validation.rs
```

### 58\. Security decision integration

Capabilities shall preserve the authoritative security outcomes, including:

| Decision          | Capability treatment                    |
| ----------------- | --------------------------------------- |
| Permit            | Continue prerequisite evaluation        |
| Deny              | Block operation                         |
| Approval required | Report outstanding approval             |
| Step-up required  | Report authentication prerequisite      |
| Indeterminate     | Do not authorise execution              |
| Not applicable    | Continue only under the approved policy |

Capabilities shall never grant a role, issue an authentication token or create an access-control permission.

The owning operation shall enforce applicable security decisions at execution time.

### PART XXIV — EXECUTION AND DEVICE CAPABILITIES

### 59\. Execution directory

```text
src/execution/
├── mod.rs
├── execution_requirements.rs
├── execution_mode.rs
├── execution_profile.rs
├── provider_binding.rs
├── readiness.rs
├── operation_class.rs
├── side_effects.rs
├── cancellation_support.rs
├── streaming_support.rs
├── batch_support.rs
└── compatibility.rs
```

### 60\. Devices directory

```text
src/devices/
├── mod.rs
├── descriptor.rs
├── platform.rs
├── architecture.rs
├── evidence.rs
├── hardware/
│   ├── mod.rs
│   ├── processor.rs
│   ├── memory.rs
│   ├── storage.rs
│   ├── accelerator.rs
│   └── secure_hardware.rs
├── peripherals/
│   ├── mod.rs
│   ├── camera.rs
│   ├── microphone.rs
│   ├── scanner.rs
│   ├── printer.rs
│   ├── barcode_reader.rs
│   └── external_storage.rs
├── connectivity/
│   ├── mod.rs
│   ├── network.rs
│   ├── bluetooth.rs
│   └── local_connections.rs
└── validation.rs
```

These modules shall describe device capability evidence supplied by native platform adapters.

They shall not directly implement camera drivers, biometric authentication, Bluetooth communication or hardware control.

### 61\. Adaptive device operation

Mobile device

Local bookkeeping and resource-aware features

Desktop

Larger reports and batch operations

Self-hosted server

Configured multi-user services

Distributed infrastructure

Verified node and provider capabilities

The same capability contracts shall operate across Android, iOS, Windows, macOS, Linux and Web wherever the required implementation and platform support are available.

### PART XXV — DEPLOYMENT AND RESOURCE CAPABILITIES

### 62\. Deployment directory

```text
src/deployment/
├── mod.rs
├── deployment_profile.rs
├── topology_reference.rs
├── machine_profile.rs
├── local.rs
├── self_hosted.rs
├── managed.rs
├── hybrid.rs
├── air_gapped.rs
├── distributed.rs
├── federated.rs
├── service_availability.rs
└── compatibility.rs
```

### 63\. Resources directory

```text
src/resources/
├── mod.rs
├── requirements.rs
├── resource_evidence.rs
├── assessment.rs
├── memory.rs
├── storage.rs
├── processing.rs
├── bandwidth.rs
├── energy.rs
├── accelerator.rs
├── configurable_budgets.rs
├── degraded_operation.rs
└── insufficient_resources.rs
```

### 64\. Resource adaptation

Capabilities shall distinguish permanent unsupported functionality from temporary resource limitations.

For example, a device with insufficient memory for a large recognition model may still support bookkeeping, transaction entry and financial reporting.

The crate shall consume resource assessments from Runtime.

Runtime shall retain responsibility for resource scheduling, task admission, backpressure and actual resource allocation.

There shall be no arbitrary architectural maximum number of Books, capabilities, providers, organisations or registered profiles.

Practical resource budgets must remain configurable and enforceable.

### PART XXVI — OFFLINE-FIRST CAPABILITIES

### 65\. Offline directory

```text
src/offline/
├── mod.rs
├── offline_profile.rs
├── local_availability.rs
├── cached_evidence.rs
├── evidence_validity.rs
├── offline_entitlement.rs
├── disconnected_resolution.rs
├── deferred_activation.rs
├── reconnect_reconciliation.rs
├── degraded_operation.rs
└── recovery.rs
```

### 66\. Offline operation

| Capability condition           | Required behaviour                          |
| ------------------------------ | ------------------------------------------- |
| Local implementation available | Resolve using valid local evidence          |
| Remote provider required       | Report unavailable or deferred              |
| Local reference data available | Continue within supported coverage          |
| Entitlement evidence expired   | Follow approved offline entitlement policy  |
| Security evidence unavailable  | Apply authoritative offline security policy |
| Installation interrupted       | Preserve previous valid state               |
| Connectivity restored          | Refresh and reconcile capability evidence   |

Vimbai's core local operations must not become dependent on a central capability-discovery server.

Offline capability resolution shall not weaken financial or security guarantees.

### PART XXVII — DISTRIBUTED AND FEDERATED CAPABILITIES

### 67\. Distributed directory

```text
src/distributed/
├── mod.rs
├── node_descriptor.rs
├── node_capabilities.rs
├── topology_reference.rs
├── capability_advertisement.rs
├── discovery_snapshot.rs
├── compatibility.rs
├── provider_candidates.rs
├── evidence_freshness.rs
├── placement_constraints.rs
├── partition_awareness.rs
├── reconciliation.rs
└── consistency.rs
```

### 68\. Federation directory

```text
src/federation/
├── mod.rs
├── federation_reference.rs
├── peer_descriptor.rs
├── advertised_capabilities.rs
├── trust_evidence.rs
├── contract_negotiation.rs
├── sovereignty_constraints.rs
├── disclosure_policy.rs
├── compatibility.rs
├── revocation.rs
└── reconciliation.rs
```

### 69\. Distributed architecture

Local node

Capability evidence

Organisation node

Capability evidence

Federated peer

Capability evidence

### Capability negotiation and resolution

Version · Trust · Compatibility · Sovereignty

### Runtime execution coordination

Existing authoritative execution infrastructure

Each participating node may advertise different capabilities.

Advertisements shall not constitute proof of trust, authorisation or financial correctness.

Runtime shall retain responsibility for distributed scheduling, execution placement, coordination and failover.

Capabilities shall not introduce another consensus algorithm or distributed execution engine.

### PART XXVIII — CONCURRENCY INFRASTRUCTURE

### 70\. Concurrency directory

```text
src/concurrency/
├── mod.rs
├── immutable_snapshots.rs
├── registry_revision.rs
├── optimistic_updates.rs
├── compare_and_swap.rs
├── activation_conflicts.rs
├── concurrent_registration.rs
├── stale_resolution.rs
├── fencing_reference.rs
└── reconciliation.rs
```

### 71\. Concurrency guarantees

Concurrent capability registration, configuration changes, activation and resolution must not produce partially visible registry states.

The design shall support immutable snapshots and revision-based updates.

Where durable concurrent updates are required, the existing database adapter shall provide the transactional guarantees.

A capability decision obtained from an earlier revision must not automatically remain valid after security, entitlement, provider or configuration changes.

Critical operations shall revalidate applicable prerequisites at the authoritative execution boundary.

### PART XXIX — RESILIENCE AND RECOVERY

### 72\. Resilience directory

```text
src/resilience/
├── mod.rs
├── failure_classification.rs
├── degraded_resolution.rs
├── provider_failure.rs
├── stale_evidence.rs
├── interrupted_activation.rs
├── interrupted_installation.rs
├── partial_transition.rs
├── recovery_plan.rs
├── reconciliation.rs
├── quarantine.rs
└── recovery_verification.rs
```

### 73\. Failure handling

| Failure                    | Required response                                   |
| -------------------------- | --------------------------------------------------- |
| Provider crashes           | Mark operational state appropriately                |
| Registry unavailable       | Use valid reconstructable snapshots where permitted |
| Pack validation fails      | Prevent activation                                  |
| Activation interrupted     | Reconcile durable operation state                   |
| Dependency removed         | Block affected new operations                       |
| Version incompatible       | Preserve last compatible configuration              |
| Evidence expired           | Refresh or return explicit unresolved outcome       |
| Network partition          | Avoid assuming remote availability                  |
| Concurrent update conflict | Retry resolution against a valid revision           |
| Capability compromised     | Quarantine through approved authority               |

Capability failure must not corrupt unrelated components.

A failure in document recognition must not make the entire accounting engine unusable.

### PART XXX — VERSIONING AND MIGRATION

### 74\. Versioning directory

```text
src/versioning/
├── mod.rs
├── capability_version.rs
├── descriptor_version.rs
├── provider_version.rs
├── profile_version.rs
├── pack_version.rs
├── schema_version.rs
├── compatibility_range.rs
├── deprecation.rs
├── retirement.rs
└── history.rs
```

### 75\. Migration directory

```text
src/migration/
├── mod.rs
├── migration_plan.rs
├── descriptor_migration.rs
├── profile_migration.rs
├── identifier_aliases.rs
├── configuration_migration.rs
├── provider_replacement.rs
├── legacy_machine_profiles.rs
├── legacy_book_catalogue.rs
├── compatibility_validation.rs
├── rollback_contract.rs
└── reconciliation.rs
```

### 76\. Historical reproducibility

Vimbai shall be able to identify which capability configuration, provider contract and relevant pack version were applicable when an operation occurred.

Historical capability metadata must not be confused with financial transaction evidence.

The existing audit, data and ledger authorities shall retain ownership of their respective records.

A capability upgrade must not rewrite historical financial entries.

### PART XXXI — PERSISTENCE BOUNDARIES

### 77\. Persistence directory

```text
src/persistence/
├── mod.rs
├── contracts.rs
├── registry_repository.rs
├── profile_repository.rs
├── configuration_repository.rs
├── lifecycle_repository.rs
├── pack_repository.rs
├── revision_repository.rs
├── snapshot_repository.rs
├── transition_record.rs
└── recovery_contract.rs
```

### 78\. Persistence ownership

Capabilities may own the logical schema and invariants of its capability records.

The database adapter shall own actual SQLite, PostgreSQL and other supported persistence implementations.

The crate shall not create an independent database engine.

Persisted capability metadata may include descriptors, configuration revisions, installation references, lifecycle transitions and resolution provenance.

Cached availability results shall be reconstructable and must not become permanent security or entitlement authority.

### PART XXXII — EVENTS AND ADMINISTRATION

### 79\. Events directory

```text
src/events/
├── mod.rs
├── event_contract.rs
├── capability_registered.rs
├── capability_updated.rs
├── capability_activated.rs
├── capability_deactivated.rs
├── capability_suspended.rs
├── provider_changed.rs
├── pack_installed.rs
├── pack_removed.rs
├── compatibility_changed.rs
└── availability_changed.rs
```

These modules shall define capability event contracts.

The existing Events crate shall own publication, transport, delivery and subscription infrastructure.

### 80\. Administration directory

```text
src/administration/
├── mod.rs
├── inspection.rs
├── inventory.rs
├── configuration_request.rs
├── activation_request.rs
├── suspension_request.rs
├── retirement_request.rs
├── impact_report.rs
├── dependency_report.rs
├── compatibility_report.rs
└── verification_report.rs
```

Admin shall retain responsibility for administrative workflows and applicable authorisation.

Capabilities shall provide the operations and reports necessary to manage capability state.

### PART XXXIII — PRESENTATION INFRASTRUCTURE

### 81\. Presentation directory

```text
src/presentation/
├── mod.rs
├── capability_summary.rs
├── category_reference.rs
├── display_metadata.rs
├── message_reference.rs
├── visibility_hint.rs
├── availability_reason.rs
├── remediation_reference.rs
├── navigation_reference.rs
└── accessibility_metadata.rs
```

### 82\. Proposed Flutter experience

### Company Book

Illustrative resolved capabilities

Accounting

Available

Invoicing

Available

Budgeting

Entitlement required

Document recognition

Provider unavailable

Transport management

Not enabled

Additional languages

Language pack required

Example only. Actual availability depends on authoritative Book, commercial, security and runtime evidence.

Users should ordinarily see capabilities relevant to their active Book and permitted context.

They should not be overwhelmed by every service Vimbai supports worldwide.

Flutter shall own the actual interface. Capabilities shall supply structured availability information and presentation references.

### PART XXXIV — SECURITY AND PRIVACY

### 83\. Security directory

```text
src/security/
├── mod.rs
├── threat_model.rs
├── descriptor_trust.rs
├── provider_trust.rs
├── pack_trust.rs
├── evidence_binding.rs
├── replay_protection_contract.rs
├── downgrade_protection.rs
├── namespace_protection.rs
├── dependency_confusion.rs
├── scope_isolation.rs
├── disclosure_constraints.rs
├── resource_protection.rs
├── quarantine_contract.rs
└── validation.rs
```

### 84\. Privacy directory

```text
src/privacy/
├── mod.rs
├── disclosure_policy.rs
├── capability_visibility.rs
├── provider_visibility.rs
├── metadata_minimisation.rs
├── sovereignty_constraints.rs
├── local_only.rs
├── remote_provider_consent.rs
└── diagnostics_redaction.rs
```

### 85\. Threat model

| Threat                          | Required protection                            |
| ------------------------------- | ---------------------------------------------- |
| Fake capability registration    | Verified ownership and registration authority  |
| Malicious provider substitution | Provider identity and compatibility validation |
| Entitlement forgery             | Authoritative commercial evidence              |
| Permission forgery              | Authoritative security evidence                |
| Dependency confusion            | Namespaced identities and approved sources     |
| Malicious capability pack       | Integrity, trust and schema verification       |
| Downgrade attack                | Mandatory minimum contract requirements        |
| Stale security decisions        | Freshness and execution-time revalidation      |
| Cross-Book information leakage  | Scope isolation                                |
| Hidden remote execution         | Explicit execution-mode constraints            |
| Resource exhaustion             | Configurable processing budgets                |
| Registry manipulation           | Revision integrity and authorised updates      |

Capabilities shall not expose sensitive internal service topology or privileged capability details to unauthorised callers.

### PART XXXV — DIAGNOSTICS AND PERFORMANCE

### 86\. Diagnostics directory

```text
src/diagnostics/
├── mod.rs
├── resolution_trace.rs
├── dependency_trace.rs
├── provider_trace.rs
├── compatibility_trace.rs
├── activation_trace.rs
├── registry_health.rs
├── stale_evidence.rs
├── error_codes.rs
├── redaction.rs
└── metrics_contract.rs
```

### 87\. Performance directory

```text
src/performance/
├── mod.rs
├── registry_indexing.rs
├── snapshot_reuse.rs
├── batch_resolution.rs
├── dependency_memoisation.rs
├── incremental_resolution.rs
├── lazy_discovery.rs
├── bounded_graph_processing.rs
├── cache_contract.rs
└── resource_budget.rs
```

### 88\. Scalability requirements

The crate shall support efficient lookup, incremental dependency resolution, batch capability assessment, immutable shared snapshots, lazy provider discovery and bounded graph traversal.

It must not repeatedly evaluate every capability in Vimbai whenever a user opens one Book.

The existing Cache component shall provide applicable shared caching infrastructure.

Performance targets shall be established through measurements rather than invented throughput guarantees.

### PART XXXVI — VALIDATION AND INDEPENDENT VERIFICATION

### 89\. Validation directory

```text
src/validation/
├── mod.rs
├── descriptor.rs
├── provider.rs
├── profile.rs
├── manifest.rs
├── dependency_graph.rs
├── configuration.rs
├── context.rs
├── evidence.rs
├── activation_plan.rs
├── lifecycle_transition.rs
├── compatibility.rs
└── registry_integrity.rs
```

### 90\. Verification directory

```text
src/verification/
├── mod.rs
├── invariant_checks.rs
├── registry_verification.rs
├── dependency_verification.rs
├── profile_verification.rs
├── pack_verification.rs
├── provider_verification.rs
├── resolution_verification.rs
├── lifecycle_verification.rs
├── historical_verification.rs
└── conformance_report.rs
```

Independent verification suites shall consume published interfaces.

The crate must not certify itself merely by returning a successful internal health status.

### PART XXXVII — PROPOSED PUBLIC API

### 91\. Public interface

```rust
#![forbid(unsafe_code)]

pub mod foundation;
pub mod identifiers;
pub mod descriptors;
pub mod registry;
pub mod discovery;
pub mod providers;
pub mod profiles;
pub mod context;
pub mod evidence;
pub mod resolution;
pub mod dependencies;
pub mod compatibility;
pub mod negotiation;
pub mod availability;
pub mod configuration;
pub mod activation;
pub mod lifecycle;
pub mod packs;
pub mod extensions;
pub mod diagnostics;
pub mod verification;
```

Other modules may remain internal unless their contracts are required by approved consumers.

### 92\. Resolver contract

```rust
pub trait CapabilityResolver {
    fn resolve(
        &self,
        request: &CapabilityRequest,
        snapshot: &CapabilitySnapshot,
        evidence: &EvidenceSet,
    ) -> Result<CapabilityDecision, CapabilityError>;
}
```

The resolver shall be deterministic for equivalent validated inputs.

It must not perform financial operations or independently obtain untrusted authorisation evidence.

### 93\. Provider contract

```rust
pub trait CapabilityProvider {
    fn descriptor(&self) -> &ProviderDescriptor;

    fn supported_capabilities(
        &self,
    ) -> &[CapabilityDescriptor];
}
```

Actual execution interfaces shall remain with the owning domain or approved runtime provider.

### 94\. Cargo manifest

```toml
[package]
name = "vimbai_capabilities"
version.workspace = true
edition.workspace = true
license.workspace = true
authors.workspace = true
description = "Universal capability infrastructure for Vimbai"

[dependencies]
serde = { workspace = true }
```

This is a proposed initial manifest.

Additional dependencies, including any existing common or platform crates, shall be selected only after auditing the workspace and checking for dependency cycles.

### PART XXXVIII — DATA AND SCHEMA STRUCTURE

### 95\. Schema directory

```text
schemas/
├── descriptors/
│   └── capability.schema.json
├── providers/
│   └── provider.schema.json
├── profiles/
│   └── profile.schema.json
├── manifests/
│   └── capability-pack.schema.json
├── evidence/
│   └── evidence-envelope.schema.json
├── resolution/
│   ├── request.schema.json
│   └── decision.schema.json
└── lifecycle/
    ├── activation-plan.schema.json
    └── transition.schema.json
```

These schemas describe internal capability metadata contracts.

Public API contracts shall be reconciled with the repository's existing `contracts/` infrastructure.

### 96\. Data directory

```text
data/
├── README.md
├── bootstrap/
│   └── bootstrap-manifest.json
├── classifications/
│   └── capability-categories.json
├── generated/
│   ├── capability-index.json
│   ├── provider-index.json
│   └── dependency-index.json
└── provenance/
    ├── generation-manifest.json
    └── source-references.json
```

Generated capability indexes must reference existing authoritative descriptors and service metadata.

They shall not become independently editable competing catalogues.

### PART XXXIX — TESTING ARCHITECTURE

### 97\. Test structure

```text
tests/
├── unit/
│   ├── identifiers.rs
│   ├── descriptors.rs
│   ├── profiles.rs
│   └── resolution.rs
├── integration/
│   ├── service_catalogue.rs
│   ├── books.rs
│   ├── monetization.rs
│   ├── access_control.rs
│   ├── runtime.rs
│   └── flutter_contract.rs
├── conformance/
│   ├── provider_contract.rs
│   ├── capability_contract.rs
│   ├── profile_contract.rs
│   └── pack_contract.rs
├── dependency/
│   ├── required_dependencies.rs
│   ├── optional_dependencies.rs
│   ├── alternatives.rs
│   ├── conflicts.rs
│   └── cycles.rs
├── lifecycle/
│   ├── registration.rs
│   ├── installation.rs
│   ├── activation.rs
│   ├── deactivation.rs
│   └── retirement.rs
├── security/
│   ├── forged_evidence.rs
│   ├── provider_substitution.rs
│   ├── downgrade.rs
│   ├── malicious_packs.rs
│   └── cross_scope_access.rs
├── concurrency/
│   ├── registry_updates.rs
│   ├── simultaneous_activation.rs
│   └── snapshot_consistency.rs
├── distributed/
│   ├── node_discovery.rs
│   ├── version_negotiation.rs
│   └── network_partition.rs
├── offline/
│   ├── local_resolution.rs
│   ├── stale_evidence.rs
│   └── reconnect.rs
├── resilience/
│   ├── interrupted_installation.rs
│   ├── interrupted_activation.rs
│   ├── provider_failure.rs
│   └── recovery.rs
├── compatibility/
│   ├── legacy_machine_profiles.rs
│   ├── legacy_book_catalogue.rs
│   └── descriptor_migration.rs
├── property/
│   ├── deterministic_resolution.rs
│   ├── graph_invariants.rs
│   └── lifecycle_invariants.rs
└── regression/
    ├── unknown_is_not_available.rs
    ├── enabled_is_not_authorised.rs
    ├── pack_removal_preserves_data.rs
    └── no_silent_remote_fallback.rs
```

### 98\. Mandatory verification scenarios

| Scenario                           | Expected result                       |
| ---------------------------------- | ------------------------------------- |
| Add a new Book                     | No capability-engine rewrite          |
| Add a new industry                 | Register independent profile          |
| Register duplicate identity        | Reject conflicting registration       |
| Introduce cyclic dependency        | Reject activation                     |
| Remove mandatory dependency        | Block affected operations             |
| Lose internet connectivity         | Preserve supported local capabilities |
| Receive malformed health response  | Return unknown or indeterminate       |
| Receive forged entitlement         | Reject evidence                       |
| Receive forged administrator claim | Reject evidence                       |
| Disable financial capability       | Preserve existing financial records   |
| Change capability provider         | Validate compatibility                |
| Install malicious pack             | Prevent activation                    |
| Interrupt installation             | Recover previous valid state          |
| Concurrent configuration changes   | Preserve consistent revisions         |
| Upgrade capability schema          | Preserve compatible consumers         |
| Request local-only execution       | Never silently transfer data remotely |
| Resolve two Books concurrently     | Preserve independent context          |
| Retire old capability              | Preserve historical references        |

### PART XL — BENCHMARKING

### 99\. Benchmarks directory

```text
benches/
├── registry_lookup.rs
├── registry_registration.rs
├── dependency_resolution.rs
├── large_dependency_graph.rs
├── profile_composition.rs
├── batch_resolution.rs
├── concurrent_resolution.rs
├── snapshot_creation.rs
├── incremental_updates.rs
├── pack_validation.rs
└── constrained_device_resolution.rs
```

Benchmark workloads shall scale according to measured device and deployment capacity.

Tests shall cover both small offline installations and large distributed configurations without imposing arbitrary permanent architectural limits.

### PART XLI — DOCUMENTATION STRUCTURE

### 100\. Documentation directory

```text
docs/
├── README.md
├── architecture/
│   ├── overview.md
│   ├── responsibility_boundaries.md
│   ├── authority_model.md
│   ├── capability_resolution.md
│   └── dependency_model.md
├── capabilities/
│   ├── identifiers.md
│   ├── descriptors.md
│   ├── registration.md
│   └── lifecycle.md
├── profiles/
│   ├── book_profiles.md
│   ├── industry_profiles.md
│   ├── organisation_profiles.md
│   └── deployment_profiles.md
├── packs/
│   ├── manifest.md
│   ├── installation.md
│   ├── activation.md
│   ├── upgrades.md
│   └── removal.md
├── integration/
│   ├── books.md
│   ├── monetization.md
│   ├── security.md
│   ├── runtime.md
│   ├── catalogue.md
│   ├── internationalisation.md
│   └── flutter.md
├── operations/
│   ├── administration.md
│   ├── offline_operation.md
│   ├── distributed_operation.md
│   ├── recovery.md
│   └── troubleshooting.md
└── verification/
    ├── conformance.md
    ├── security_testing.md
    ├── performance_testing.md
    └── readiness_assessment.md
```

Each significant implemented source file shall document its responsibility, authority boundaries, invariants, inputs, outputs, error behaviour and verification requirements.

### PART XLII — MANDATORY ARCHITECTURAL INVARIANTS

### 101\. Authority invariants

| ID      | Requirement                                      |
| ------- | ------------------------------------------------ |
| CAP-001 | Never duplicate Ledger Core                      |
| CAP-002 | Never perform financial posting                  |
| CAP-003 | Never duplicate accounting rules                 |
| CAP-004 | Never duplicate monetary arithmetic              |
| CAP-005 | Never establish competing Book identity          |
| CAP-006 | Never establish competing tenancy authority      |
| CAP-007 | Never establish competing identity authority     |
| CAP-008 | Never issue independent commercial entitlements  |
| CAP-009 | Never establish competing RBAC or ABAC           |
| CAP-010 | Never override authoritative security decisions  |
| CAP-011 | Never duplicate the repository service catalogue |
| CAP-012 | Never duplicate API contracts                    |
| CAP-013 | Never duplicate runtime execution                |
| CAP-014 | Never duplicate database infrastructure          |
| CAP-015 | Never duplicate event transport                  |

### 102\. Capability invariants

| ID      | Requirement                                            |
| ------- | ------------------------------------------------------ |
| CAP-016 | Every capability has stable identity                   |
| CAP-017 | Every capability has declared ownership                |
| CAP-018 | Every provider has verifiable provenance               |
| CAP-019 | Dependencies must be resolvable                        |
| CAP-020 | Dependency cycles must be detected                     |
| CAP-021 | Unknown availability is not available                  |
| CAP-022 | Enabled does not mean authorised                       |
| CAP-023 | Installed does not mean operational                    |
| CAP-024 | Entitled does not mean authorised                      |
| CAP-025 | Authorised does not guarantee financial validity       |
| CAP-026 | Profiles must be extensible                            |
| CAP-027 | Adding a Book must not require engine rewriting        |
| CAP-028 | Adding an industry must not require engine rewriting   |
| CAP-029 | Capability decisions must be explainable               |
| CAP-030 | Resolution must be deterministic for equivalent inputs |

### 103\. Security and resilience invariants

| ID      | Requirement                                                 |
| ------- | ----------------------------------------------------------- |
| CAP-031 | Safe Rust only within crate implementation                  |
| CAP-032 | Validate all external manifests                             |
| CAP-033 | Reject forged evidence                                      |
| CAP-034 | Preserve Book and organisation isolation                    |
| CAP-035 | Preserve caller-specific context                            |
| CAP-036 | Preserve mandatory security requirements                    |
| CAP-037 | Prevent unauthorised capability activation                  |
| CAP-038 | Prevent silent provider substitution                        |
| CAP-039 | Prevent silent remote execution                             |
| CAP-040 | Protect against dependency confusion                        |
| CAP-041 | Protect against capability downgrade attacks                |
| CAP-042 | Preserve valid previous configuration during failed updates |
| CAP-043 | Recover interrupted lifecycle transitions                   |
| CAP-044 | Support offline resolution                                  |
| CAP-045 | Preserve independent failure isolation                      |
| CAP-046 | Bound resource consumption                                  |
| CAP-047 | Preserve consistent concurrent snapshots                    |
| CAP-048 | Never delete financial data through capability removal      |
| CAP-049 | Preserve historical capability references                   |
| CAP-050 | Revalidate critical execution prerequisites                 |

### 104\. Maintainability invariants

| ID      | Requirement                                       |
| ------- | ------------------------------------------------- |
| CAP-051 | Respect repository dependency rules               |
| CAP-052 | Reuse existing common types                       |
| CAP-053 | Avoid competing registries                        |
| CAP-054 | Avoid competing package-distribution systems      |
| CAP-055 | Avoid hardcoded exhaustive capability inventories |
| CAP-056 | Avoid hardcoded commercial policies               |
| CAP-057 | Avoid hardcoded worldwide Book inventories        |
| CAP-058 | Support configurable resource budgets             |
| CAP-059 | Support versioned contracts                       |
| CAP-060 | Support independently extensible providers        |
| CAP-061 | Support backward-compatible migration             |
| CAP-062 | Support independently verifiable conformance      |
| CAP-063 | Preserve generated metadata provenance            |
| CAP-064 | Document implemented responsibilities             |
| CAP-065 | Prohibit empty placeholder implementations        |
| CAP-066 | Require evidence for readiness claims             |

### PART XLIII — IMPLEMENTATION ROADMAP

### 105\. Ordered implementation programme

| Stage | Required work                                      |
| ----- | -------------------------------------------------- |
| 1     | Complete repository governance inspection          |
| 2     | Audit existing capability-related consumers        |
| 3     | Reconcile service catalogue ownership              |
| 4     | Reconcile existing machine-profile implementations |
| 5     | Reconcile Flutter Book services catalogue          |
| 6     | Reconcile Books design                             |
| 7     | Reconcile Monetization design                      |
| 8     | Reconcile Runtime design and implementation        |
| 9     | Reconcile Security and Access Control              |
| 10    | Approve responsibility boundaries                  |
| 11    | Establish crate manifest                           |
| 12    | Register workspace member                          |
| 13    | Implement foundation contracts                     |
| 14    | Implement identifiers                              |
| 15    | Implement descriptors                              |
| 16    | Implement classification                           |
| 17    | Implement registry                                 |
| 18    | Implement registry revisions                       |
| 19    | Implement provider contracts                       |
| 20    | Implement capability discovery                     |
| 21    | Implement profile contracts                        |
| 22    | Implement profile composition                      |
| 23    | Implement context contracts                        |
| 24    | Implement evidence contracts                       |
| 25    | Implement dependency graph                         |
| 26    | Implement cycle detection                          |
| 27    | Implement dependency resolution                    |
| 28    | Implement compatibility assessment                 |
| 29    | Implement negotiation                              |
| 30    | Implement availability states                      |
| 31    | Implement deterministic capability resolver        |
| 32    | Implement configuration contracts                  |
| 33    | Implement activation planning                      |
| 34    | Implement lifecycle transitions                    |
| 35    | Implement pack manifests                           |
| 36    | Implement pack validation                          |
| 37    | Implement installation planning                    |
| 38    | Implement pack update and removal planning         |
| 39    | Implement extension contracts                      |
| 40    | Implement entitlement evidence integration         |
| 41    | Implement authorisation evidence integration       |
| 42    | Implement execution capability contracts           |
| 43    | Implement device capability contracts              |
| 44    | Implement deployment profiles                      |
| 45    | Implement resource assessments                     |
| 46    | Implement offline resolution                       |
| 47    | Implement distributed capability contracts         |
| 48    | Implement federation contracts                     |
| 49    | Implement concurrency controls                     |
| 50    | Implement recovery and reconciliation              |
| 51    | Implement versioning                               |
| 52    | Implement migration                                |
| 53    | Integrate existing persistence adapters            |
| 54    | Integrate Events                                   |
| 55    | Integrate Admin                                    |
| 56    | Implement presentation contracts                   |
| 57    | Implement security validation                      |
| 58    | Implement privacy constraints                      |
| 59    | Implement diagnostics                              |
| 60    | Implement performance optimisations                |
| 61    | Integrate existing catalogue generation            |
| 62    | Migrate machine-profile consumers                  |
| 63    | Migrate Flutter capability consumers               |
| 64    | Execute conformance tests                          |
| 65    | Execute dependency tests                           |
| 66    | Execute lifecycle tests                            |
| 67    | Execute security tests                             |
| 68    | Execute concurrency tests                          |
| 69    | Execute offline and distributed tests              |
| 70    | Execute recovery tests                             |
| 71    | Execute compatibility tests                        |
| 72    | Execute benchmarks                                 |
| 73    | Complete documentation                             |
| 74    | Complete independent architectural review          |
| 75    | Assess formal readiness                            |

### PART XLIV — D4 READINESS REQUIREMENTS

### 106\. Proposed acceptance gates

Proposed capability infrastructure acceptance checklist

### 0 / 40

### 0%

Repository governance reconciled

Existing capability consumers audited

Catalogue ownership reconciled

Books responsibilities reconciled

Monetization responsibilities reconciled

Runtime responsibilities reconciled

Security boundaries approved

Ledger Core independence verified

Workspace dependencies approved

Capability identifiers specified

Descriptor contracts specified

Registry contracts specified

Provider contracts specified

Book profile extensibility specified

Industry profile extensibility specified

Context isolation specified

Evidence authority specified

Dependency resolution specified

Cycle detection specified

Compatibility specified

Negotiation specified

Availability semantics specified

Activation lifecycle specified

Pack architecture specified

Pack security specified

Entitlement integration specified

Authorisation integration specified

Device and deployment contracts specified

Offline operation specified

Distributed and federated operation specified

Concurrency guarantees specified

Recovery and reconciliation specified

Historical versioning specified

Persistence boundaries specified

Flutter integration reconciled

Security threat model completed

Conformance verification specified

Performance verification specified

Independent architectural review completed

Formal D4 requirements satisfied

Reset checklist

This is a proposed acceptance instrument, not an independently measured D4 assessment.

### PART XLV — LONG-TERM IMPACT

### 107\. Expansion without architectural rewriting

| Future expansion               | Required adaptation                                      |
| ------------------------------ | -------------------------------------------------------- |
| New Book                       | Register Book capability profile                         |
| New industry                   | Register industry profile                                |
| New financial service          | Register descriptor and provider                         |
| New country                    | Register applicable jurisdiction and resource references |
| New language                   | Register approved linguistic pack                        |
| New accounting standard        | Register supported framework references                  |
| New device                     | Register verified device capability evidence             |
| New operating system           | Supply compatible platform adapters                      |
| New database backend           | Register supported persistence capability                |
| New integration                | Register approved integration provider                   |
| New deployment model           | Register deployment capability profile                   |
| New financial institution type | Compose applicable capabilities                          |

The universal capability engine should remain substantially unchanged for ordinary extensions.

### 108\. Relationship to Vimbai's entire architecture

Every Book type

Every supported industry

Every supported language

Every supported jurisdiction

Every supported device

Every deployment model

### Vimbai Capabilities

Universal discovery, composition, compatibility and availability infrastructure

Common foundations

Financial domains

Platform services

Application orchestration

Runtime

Infrastructure adapters

### One authoritative Ledger Core

Independent financial integrity, regardless of enabled capabilities

### PART XLVI — REPOSITORY VERIFICATION STATUS

### 109\. Actual work performed

| Inspection                              | Status                     |
| --------------------------------------- | -------------------------- |
| Repository access                       | Successful                 |
| Commit pinned                           | Verified                   |
| Complete platform directory inventory   | Retrieved                  |
| Capabilities directory absence          | Verified                   |
| Existing machine-profile implementation | Fully inspected            |
| Existing service catalogue README       | Fully inspected            |
| Flutter Book services catalogue         | Opening source inspected   |
| Books design                            | Opening sections inspected |
| Monetization design                     | Opening sections inspected |
| Dependency rules                        | Relevant rules inspected   |
| Complete runtime source audit           | Pending                    |
| Complete capability consumer audit      | Pending                    |
| Complete sibling design reconciliation  | Pending                    |
| Workspace dependency selection          | Pending                    |
| Compilation and testing                 | Not executed               |
| Repository modifications                | None                       |
| Formal D4 certification                 | Not established            |

### 110\. Design decisions and limitations

The proposed Capabilities crate is grounded in the actual repository structure and verified existing capability-related implementations.

The proposed module hierarchy, capability pack model, resolution states, provider contracts, lifecycle contracts and readiness gates are architectural recommendations.

I have not completed a full source-level audit of every runtime, gateway, domain, security and Flutter consumer at the pinned commit. That reconciliation remains necessary before implementation.

The capability pack architecture also requires coordination with the existing Books, Runtime, Internationalisation, Monetization and distribution designs to ensure there is only one authority for each responsibility.

No files have been modified, no pull request has been created and no implementation has been claimed.

### PART XLVII — PERMANENT ARCHITECTURAL MANDATE

### 111\. Final specification

The `platform/capabilities/` crate shall become Vimbai's universal infrastructure for understanding what the system supports, where it supports it, under which conditions it is available and how it can be extended safely.

Vimbai shall be capable of running with only essential bookkeeping functionality on a constrained offline device, while another installation may provide extensive financial, commercial, analytical, industrial and institutional functionality.

Both installations shall use the same capability architecture.

Adding new functionality shall ordinarily mean registering descriptors, providers, profiles and verified capability packs rather than rewriting the platform.

The capability infrastructure must remain independent of concrete Book types, commercial prices, financial algorithms, operating systems and deployment models.

One capability engine. Unlimited architectural extensibility. Independent domain ownership. Context-aware functionality. Offline-first operation. Sovereign deployment. One authoritative Ledger Core.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/crates/platform/capabilities/CAPABILITIES-DESIGN.md:7](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/capabilities/CAPABILITIES-DESIGN.md#L7).

Observed source: Pinned master describes a proposed capability infrastructure rather than proof of installed implementation.

Required boundary: Catalogue descriptors retain exact capability identity, owner and provider edition separately from reported operational readiness; archived Rev168 path count is historic design scope and does not establish all contracts are qualified or runtime tested.

**File-specific proposed acceptance (NotRun):** A stub capability registry lists C1 and C2 with equivalent display labels but independent provider editions. C1 has readiness observation and C2 lacks it. Report retains both identities and distinguishes observed and unresolved; no authority decision or capability action is performed.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns operational capability discovery and resolution.

## Does not own

This file does not own identity authentication, actor permissions, custody or authoritative posting.

## Invariants

Revision 51 source observation at 2187ba166dcc (blob bfe523b361fc4cbcc52ac2d5e4c7413b6b6c5dc6): Dedicated directory is design-only; route listings do not prove implementation.

Proposed readiness behavior: Bind provider version, scope eligibility and current operational evidence; unsupported stays explicit, not stale discovery cache.

Revision 39 source observation at 2187ba166dcc (blob bfe523b361fc4cbcc52ac2d5e4c7413b6b6c5dc6): Dedicated directory is design-only and is not a runtime authorization provider at the pin.
Proposed protected behavior: Combine registered support, explicit commercial requirement, trusted access decision and owner's operational readiness. No positive input substitutes for a missing required input.

## Integration

```text
authorized commercial entitlements and capability resolution
   ↓
scoped entitlement and capability resolution
   ↓
authorized Book, service and domain consumers
```

## Scalability

No semantic limit is imposed on Book profiles, plan revisions or capability registrations. Use explicit memory and work budgets.

## Determinism

Freeze effective and recorded cuts, units, source versions and stable ordering.

## Resource safety

Use bounded native Safe Rust concurrency and no external waits under write locks.

## Errors

Distinguish unknown effect, stale revision, conflicting operation key, incomplete evidence and refusal.

## Serialization

Record deployment role, actual artifact/config generations, target profile, cutoff and typed evidence independently. Redact secrets and protected identifiers.

Versioned scoped IDs and effective/revision cuts. Preserve exact decimal strings with their currency or time unit, and explicit missing and withheld states where applicable.

## Testing

Proposed acceptance IDs GW06, GW11, GW12 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs ME02, ME07, ME09, ME10 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---




---

### Revision 39: resolving availability without granting authority

Capability identity is stable namespace/name plus negotiated schema version, not a pricing tier or deploy alias. Registry records owner, supported schemas, required evidence types and operation classification. Resolve authenticated Book/profile, installed implementation and operational readiness, scope-bound commercial policy (including explicitly not required), and current actor permission from their respective owners. Preserve distinctions between Unsupported, Unavailable, NoEntitlement, Denied and Indeterminate internally; externally redact the reason when it would reveal protected information. Unknown mandatory metadata is never permissive. Permits allow the caller to ask the domain owner; they are not durable acceptance or ledger evidence.

Cache immutable decisions only under complete scope (including effect and actor where applicable), version, cutoff and shortest applicable expiry. At execution revalidate revision and expiry; stale events never upgrade permissions. Expired managed service cannot turn a previously valid local baseline into a paywall, but local authorization still applies. Admit native concurrent work under per-scope budgets; fail before side effects when any required authority cannot be reached. ME02, ME07, ME09 and ME10 are proposed validation cases.

### Rev168: Capabilities file-level implementation readiness

The pinned map contains 711 Rust paths. This overlay adds the remaining 711 colocated contracts and preserves original source and design content. [Acceptance and compatibility](CAPABILITIES-ACCEPTANCE-168.md) documents the qualified boundary; new acceptance is NotRun. This area remains design-only. No source or workflow changed.
