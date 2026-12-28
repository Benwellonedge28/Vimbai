**Status:** design specification. It is not evidence that anything described here is implemented.

### VIMBAI — INTEGRATIONS PLATFORM DESIGN

Proposed master document: `rust/crates/platform/integrations/INTEGRATIONS-DESIGN.md`

| Specification           | Definition                                           |
| ----------------------- | ---------------------------------------------------- |
| System                  | Vimbai                                               |
| Architectural layer     | Platform                                             |
| Component               | Integrations                                         |
| Existing package        | vimbai_service_integrations                          |
| Implementation language | Safe Rust                                            |
| Architecture            | Modular, extensible, offline-first                   |
| Deployment              | Local, self-hosted, cloud, distributed and federated |
| Target readiness        | D4                                                   |
| Development strategy    | Expand the existing crate                            |
| Financial authority     | Ledger Core and authoritative financial domains      |

### 1\. Purpose

The Integrations crate shall provide Vimbai's universal external-system interoperability infrastructure.

It shall enable individuals, households, communities, businesses, financial institutions, governments and international organisations to exchange information with external systems without introducing provider-specific dependencies into Vimbai's financial core.

The crate shall support:

* Universal connector infrastructure and third-party extensibility.

* External software, hardware and institutional connectivity.

* International financial and business exchange standards.

* Streaming, batch, synchronous and asynchronous exchange.

* Historical data migration and incremental imports.

* External operation reconciliation and independently verifiable receipts.

* Offline operation and deferred external submissions.

* Distributed and federated interoperability.

* Zero-trust security through existing Security contracts.

* Privacy, sovereignty and provider independence.

* Exact monetary preservation.

* Resource-adaptive execution and failure isolation.

Adding a provider, jurisdiction, organisation, external protocol or Book type shall not require rewriting the integration engine.

Vimbai shall remain independently operational even when all external integrations are unavailable or disabled.

### 2\. Verified repository baseline

I accessed the repository again through the Repository Manager and pinned the inspection to:

`b3701b25471cb4cee8268b9b0e3c9dd4d7f27d1f`

[View the inspected Integrations crate](https://github.com/Benwellonedge28/Vimbai/tree/b3701b25471cb4cee8268b9b0e3c9dd4d7f27d1f/rust/crates/platform/integrations)

### 2.1 Existing structure

```text
rust/crates/platform/integrations/
├── Cargo.toml
└── src/
    ├── graphql.rs
    └── lib.rs
```

| File           | Verified size |
| -------------- | ------------- |
| Cargo.toml     | 344 bytes     |
| src/lib.rs     | 225 bytes     |
| src/graphql.rs | 33,623 bytes  |
| Total          | 34,192 bytes  |

The crate still has the same file structure as the previous inspection.

### 2.2 Critical implementation findings

The existing `graphql.rs` explicitly documents that it is a compatibility facade inherited from an earlier implementation.

Its current behaviour includes:

* Fixed sample records instead of authoritative financial information.

* Mutations returning identifiers and success responses without writing records.

* Accepted but ignored query filters.

* Six hardcoded currency exchange rates.

* Unknown currency conversions silently using a rate of `1.0`.

* Unsupported GraphQL aliases and fragments.

* Restricted variable handling.

* An independent exact journal-balancing check.

* A `graphql_request(payload: &Value)` interface without an explicit authenticated execution context.

The source uses `vimbai_common::Money`, which should be preserved rather than introducing another monetary representation.

Production financial mutations must never use the existing fabricated-success behaviour. Compatibility requirements cannot override financial correctness.

### 2.3 Additional findings from the complete GraphQL source

I have now retrieved all 33,620 characters of `graphql.rs`, including its existing tests.

The complete inspection confirms additional problems:

| Implementation                                           | Required correction                                              |
| -------------------------------------------------------- | ---------------------------------------------------------------- |
| Numeric parser falls back to f64                         | Preserve exact decimal representations                           |
| to_f64_lossy() used in financial responses               | Use authoritative monetary wire contracts                        |
| Currency conversion rounds amounts to two decimal places | Apply authoritative precision and rounding policies              |
| Variables substituted directly into query text           | Use typed GraphQL variable binding                               |
| String parser processes individual bytes as characters   | Implement correct Unicode handling                               |
| Recursive selection and value parsing                    | Enforce configurable execution and parsing budgets               |
| Missing monetary fields become zero                      | Validate required fields explicitly                              |
| Empty journal lines can satisfy the balance comparison   | Delegate complete journal validation to Ledger Core              |
| Health query always returns healthy                      | Consume actual runtime health evidence                           |
| Unknown selected fields silently omitted                 | Perform schema validation                                        |
| Sample journal can contain inconsistent lines and totals | Retrieve authoritative ledger records                            |
| Tests explicitly expect fabricated identifiers           | Replace unsafe compatibility expectations with correctness tests |

The existing tests are particularly important: they deliberately preserve several unsafe historical behaviours. Passing those tests would not establish production readiness.

The current implementation contains useful compatibility information, but it must not remain the authoritative production execution path.

### 3\. Design authority and repository governance

The design shall comply with Vimbai's root `AGENTS.md`, applicable architectural decisions, published contracts and approved roadmap.

The inspected repository governance explicitly requires financial correctness, architectural consistency, privacy, security, offline-first operation, explicit ownership, deterministic behaviour, database neutrality, extensibility, auditability, portability and operational resilience.

The following terminology applies throughout this proposed specification:

* MUST / SHALL: Mandatory requirement.

* MUST NOT / SHALL NOT: Prohibited behaviour.

* SHOULD: Requirement from which deviation requires documented justification.

* MAY: Permitted behaviour.

The proposed design remains subject to architectural reconciliation before normative D4 approval.

### PART I — ARCHITECTURAL FOUNDATION

### 4\. Fundamental responsibilities

Integrations shall own external interoperability semantics, including:

| Responsibility            | Description                                        |
| ------------------------- | -------------------------------------------------- |
| Connector management      | Registration, configuration and lifecycle          |
| Provider management       | External provider descriptions and capabilities    |
| Connection management     | Authorised external connection definitions         |
| Protocol interoperability | External protocol bindings                         |
| Schema interoperability   | External schema interpretation and compatibility   |
| Transformation            | Deterministic translation between representations  |
| External references       | Associations between external and Vimbai records   |
| Data exchange             | Inbound, outbound and bidirectional exchange       |
| Migration                 | External-system migration coordination             |
| Reconciliation            | External operation and exchange reconciliation     |
| External receipts         | Evidence of external operation outcomes            |
| Federation                | Interoperability between independent installations |
| Extensions                | Third-party connector contracts                    |
| Portability               | Exportable integration configurations              |
| Verification              | Connector and interoperability conformance         |

### 5\. Architectural position

Financial institutions

Governments

Enterprise systems

Cloud providers

Hardware and IoT

Independent Vimbai installations

Transport adapters

### Platform Integrations

Provider and connector registry

Connection and capability management

Protocol and schema interoperability

Transformation and validation

Exchange coordination

External operation reconciliation

Application orchestration

Ledger Core

Accounting and financial domains

Books and Documents

Security and Access Control

Events and Offline Sync

Runtime and Database

Integrations shall not directly bypass authoritative application services to mutate another domain's records.

### 6\. Responsibility boundaries

| Component               | Authoritative responsibility                                     |
| ----------------------- | ---------------------------------------------------------------- |
| kernel/ledger-core      | Financial posting, balancing, immutability and ledger invariants |
| kernel/ledger-services  | Ledger service operations and authoritative ledger queries       |
| domains/accounting      | Accounting recognition, measurement and orchestration            |
| domains/banking         | Banking business semantics                                       |
| domains/payments        | Applicable payment records and settlement observations           |
| domains/taxation        | Tax determination                                                |
| domains/reporting       | Financial and institutional reporting                            |
| domains/data            | Domain data management                                           |
| domains/compliance      | Regulatory obligations and compliance decisions                  |
| domains/audit           | Independent assurance                                            |
| domains/security        | Security policies, decisions, protection and enforcement         |
| domains/identity        | Economic and legal identity                                      |
| domains/multimodal      | OCR, recognition and multimodal extraction                       |
| domains/workflow        | Business workflows                                               |
| domains/automation      | Automated business operations                                    |
| platform/identity       | Authentication and authentication evidence                       |
| platform/access-control | RBAC and ABAC                                                    |
| platform/tenancy        | Organisation and access boundaries                               |
| platform/books          | Proposed Book lifecycle and encrypted containers                 |
| platform/documents      | Document lifecycle and authoritative document representation     |
| platform/events         | Internal event distribution                                      |
| platform/webhooks       | Webhook transport and delivery lifecycle                         |
| platform/notifications  | Human-facing communications                                      |
| platform/alerts         | Alert evaluation                                                 |
| platform/cache          | Cache management                                                 |
| platform/admin          | Administrative control plane                                     |
| platform/offline-sync   | Authoritative replica synchronisation                            |
| Monetization            | Subscription and entitlement decisions                           |
| Intelligence            | Reasoning and recommendations                                    |
| Runtime                 | Execution, scheduling, isolation and resource management         |
| adapters/database       | Physical persistence and database transactions                   |
| adapters/gateway        | Public API entry points                                          |
| adapters/wire           | Canonical wire representation                                    |
| application             | Cross-component orchestration                                    |
| common                  | Shared primitives and authoritative common definitions           |

References to proposed or locally developed components do not establish that their implementations are already available in the inspected GitHub commit.

### 7\. Fundamental guarantees

Universal interoperability

Extensibility

Zero-trust security

Privacy preservation

Offline-first operation

Federation

Scalability

Modularity

Recoverability

Traceability

Idempotency

Self-hosting

Exact monetary preservation

Compatibility

Resource adaptability

Failure isolation

Verifiability

Safe Rust

### PART II — COMPLETE CRATE STRUCTURE

### 8\. Expanded root architecture

```text
rust/crates/platform/integrations/
├── AGENTS.md
├── Cargo.toml
├── README.md
├── INTEGRATIONS-DESIGN.md
├── INTEGRATIONS-CONTRACT.md
├── CHANGELOG.md
│
├── src/
│   ├── lib.rs
│   ├── graphql.rs
│   ├── error.rs
│   ├── result.rs
│   │
│   ├── foundation/
│   ├── contracts/
│   ├── registry/
│   ├── providers/
│   ├── connectors/
│   ├── connections/
│   ├── capabilities/
│   ├── discovery/
│   ├── configuration/
│   ├── protocols/
│   ├── authentication_binding/
│   ├── schemas/
│   ├── standards/
│   ├── transformation/
│   ├── external_references/
│   ├── ingestion/
│   ├── publication/
│   ├── exchange/
│   ├── streaming/
│   ├── batching/
│   ├── pagination/
│   ├── orchestration/
│   ├── external_operations/
│   ├── reconciliation/
│   ├── file_exchange/
│   ├── import/
│   ├── export/
│   ├── migration/
│   ├── offline/
│   ├── federation/
│   ├── distributed_binding/
│   ├── security_binding/
│   ├── privacy/
│   ├── policies/
│   ├── persistence/
│   ├── concurrency/
│   ├── reliability/
│   ├── resources/
│   ├── extensions/
│   ├── portability/
│   ├── simulation/
│   ├── verification/
│   ├── administration/
│   ├── observability/
│   ├── diagnostics/
│   ├── integration/
│   ├── events/
│   ├── workloads/
│   └── compatibility/
│
├── catalog/
├── contracts/
├── specifications/
├── sdk/
├── docs/
├── tests/
├── benches/
├── fixtures/
└── examples/
```

This structure consolidates the overlapping modules from both previous architectural proposals.

The existing `graphql.rs` shall remain during consumer migration. Rust modules shall not simultaneously define `graphql.rs` and `graphql/mod.rs` at the same module level.

The proposed directories are implementation boundaries, not a requirement to create empty modules or placeholder files.

### 9\. Crate entry point

### `src/lib.rs`

Responsibilities:

* Enforce `#![forbid(unsafe_code)]`.

* Declare approved modules.

* Expose stable public integration interfaces.

* Protect internal implementation details.

* Preserve supported compatibility exports.

* Prevent accidental exposure of secrets and internal provider state.

It shall not initialise network connections, create background workers or maintain mutable global provider state.

### 10\. Cargo manifest

The existing package name shall be retained:

```toml
[package]
name = "vimbai_service_integrations"
version = "0.1.0"
edition = "2021"
license = "MIT"
```

The existing dependencies are:

```toml
[dependencies]
serde_json = { workspace = true }
vimbai_common = { path = "../../common" }
vimbai_store = { path = "../../adapters/database" }
```

Additional dependencies shall be introduced only after dependency reconciliation, security review, licensing review and justification.

Provider-specific libraries should not become mandatory dependencies for every Vimbai installation.

### PART III — CORE INTEGRATION INFRASTRUCTURE

### 11\. Foundation

```text
src/foundation/
├── mod.rs
├── integration_id.rs
├── provider_id.rs
├── connector_id.rs
├── connection_id.rs
├── operation_id.rs
├── exchange_id.rs
├── mapping_id.rs
├── revision.rs
├── direction.rs
├── lifecycle_state.rs
├── scope.rs
├── provenance_reference.rs
└── authority_reference.rs
```

The foundation shall establish integration-specific identities and primitive semantics.

It shall reuse authoritative common types for money, dates, currencies, units, timestamps, identifiers and other shared primitives.

No independent monetary or cryptographic primitives shall be introduced.

### 12\. Contracts

```text
src/contracts/
├── mod.rs
├── connector.rs
├── provider.rs
├── connection.rs
├── transport.rs
├── capability.rs
├── discovery.rs
├── schema.rs
├── transformation.rs
├── exchange.rs
├── operation.rs
├── receipt.rs
├── reconciliation.rs
├── persistence.rs
├── credential_provider.rs
├── security_context.rs
├── execution.rs
├── resource_budget.rs
└── compatibility.rs
```

Contracts shall define stable interfaces between Integrations and its consumers.

Each contract shall specify:

* Inputs and outputs.

* Preconditions and postconditions.

* Authority and scope.

* Failure semantics.

* Idempotency requirements.

* Resource requirements.

* Compatibility guarantees.

* Evidence requirements.

Published contracts shall follow Vimbai's authoritative repository-level contract conventions.

### 13\. Registry

```text
src/registry/
├── mod.rs
├── integration_registry.rs
├── registration.rs
├── lookup.rs
├── enumeration.rs
├── namespace.rs
├── registry_revision.rs
├── dependency_resolution.rs
├── conflict_detection.rs
│
├── validation/
│   ├── mod.rs
│   ├── descriptor_validation.rs
│   ├── identifier_validation.rs
│   └── compatibility_validation.rs
│
└── lifecycle/
    ├── mod.rs
    ├── activation.rs
    ├── suspension.rs
    └── retirement.rs
```

The registry shall support extensible integration descriptors without requiring hardcoded provider enumerations.

Provider, connector, protocol and schema definitions shall have one authoritative owner. The central registry shall reference these definitions rather than maintain competing copies.

### 14\. Providers

```text
src/providers/
├── mod.rs
├── provider_descriptor.rs
├── provider_namespace.rs
├── provider_registry.rs
├── provider_version.rs
├── provider_capabilities.rs
├── provider_endpoint.rs
├── provider_requirements.rs
├── provider_limitations.rs
├── provider_status.rs
│
├── lifecycle/
│   ├── mod.rs
│   ├── registration.rs
│   ├── verification_binding.rs
│   ├── activation.rs
│   ├── suspension.rs
│   ├── replacement.rs
│   └── retirement.rs
│
└── compatibility/
    ├── mod.rs
    ├── supported_versions.rs
    ├── version_negotiation.rs
    └── deprecation.rs
```

A provider may represent an institution, software platform, hardware system, independent installation or other external authority.

Provider registration does not automatically establish trust or authorisation.

### 15\. Connectors

```text
src/connectors/
├── mod.rs
├── connector.rs
├── connector_descriptor.rs
├── connector_registry.rs
├── connector_factory.rs
├── connector_context.rs
├── connector_version.rs
├── connector_capabilities.rs
├── connector_configuration.rs
│
├── lifecycle/
│   ├── mod.rs
│   ├── registration.rs
│   ├── configuration.rs
│   ├── activation.rs
│   ├── suspension.rs
│   ├── upgrade.rs
│   └── retirement.rs
│
├── inbound/
│   ├── mod.rs
│   ├── polling.rs
│   ├── streaming_binding.rs
│   ├── webhook_binding.rs
│   └── file_binding.rs
│
├── outbound/
│   ├── mod.rs
│   ├── request.rs
│   ├── submission.rs
│   └── publication.rs
│
├── bidirectional/
│   ├── mod.rs
│   ├── exchange_binding.rs
│   ├── acknowledgement_binding.rs
│   └── reconciliation_binding.rs
│
└── validation/
    ├── mod.rs
    ├── contract_validation.rs
    ├── capability_validation.rs
    └── configuration_validation.rs
```

Every connector shall declare its supported operations, protocols, versions, schemas, credential requirements, side effects, resource requirements and failure semantics.

Adding a connector shall not require modifying Ledger Core, Accounting or unrelated financial domains.

### 16\. Connector categories

The architecture shall accommodate the following candidate categories through declarative registration.

| Sector                | Integration capabilities                           |
| --------------------- | -------------------------------------------------- |
| Banking               | Statements, balances, transaction observations     |
| Mobile money          | Wallet records and transaction evidence            |
| Payment providers     | External settlement information                    |
| Accounting            | Historical and incremental financial records       |
| ERP                   | Enterprise operational information                 |
| Government            | Public administration and statutory exchange       |
| Taxation              | Returns, assessments and filing receipts           |
| Electronic invoicing  | Invoice exchange and acknowledgements              |
| Commerce              | Orders, sales and marketplace records              |
| POS                   | Sales and terminal observations                    |
| Payroll               | Payroll inputs and results                         |
| Insurance             | Policies, premiums and claims                      |
| Pensions              | Contributions and benefit information              |
| Investment            | Trades, holdings and market observations           |
| Market data           | Prices, rates and financial instruments            |
| Procurement           | Purchasing and supplier information                |
| Inventory             | Stock and warehouse movements                      |
| Logistics             | Shipping and transportation                        |
| Manufacturing         | Production and industrial information              |
| Agriculture           | Agricultural operational records                   |
| Education             | Institutional financial and administrative records |
| Healthcare            | Authorised financial and administrative exchange   |
| CRM                   | Customer and relationship information              |
| Human resources       | Employee information                               |
| Documents             | External document repositories                     |
| Cloud storage         | Authorised protected package exchange              |
| Communication         | External communication provider bindings           |
| Identity              | External identity provider connectivity            |
| Hardware              | Scanners, terminals, meters and sensors            |
| IoT                   | Continuous device observations                     |
| Business intelligence | Analytical information exchange                    |
| Regulatory            | Compliance information exchange                    |
| Legacy systems        | Older software and database formats                |
| Federation            | Independent Vimbai installations                   |
| Custom                | Independently developed integrations               |

These categories shall not be hardcoded industry profiles or claims of existing provider agreements.

### 17\. Connections

```text
src/connections/
├── mod.rs
├── connection.rs
├── connection_descriptor.rs
├── connection_scope.rs
├── connection_configuration.rs
├── connection_revision.rs
├── connection_status.rs
├── connection_capabilities.rs
│
├── lifecycle/
│   ├── mod.rs
│   ├── create.rs
│   ├── validate.rs
│   ├── authorise.rs
│   ├── activate.rs
│   ├── suspend.rs
│   ├── reconnect.rs
│   ├── revoke.rs
│   └── retire.rs
│
└── sessions/
    ├── mod.rs
    ├── external_session_reference.rs
    ├── session_requirements.rs
    ├── session_expiry.rs
    └── session_renewal_binding.rs
```

A connection represents a specific authorised association with an external system.

Connections shall be independently scoped to applicable deployments, organisations, Books or authorised principals.

Installing a connector shall not automatically grant it access to any Book.

### 18\. Capabilities

```text
src/capabilities/
├── mod.rs
├── capability_descriptor.rs
├── capability_registry.rs
├── capability_requirement.rs
├── capability_constraint.rs
├── capability_resolution.rs
│
└── negotiation/
    ├── mod.rs
    ├── protocol_negotiation.rs
    ├── version_negotiation.rs
    ├── schema_negotiation.rs
    ├── operation_negotiation.rs
    └── negotiation_result.rs
```

Capability availability shall remain distinct from authorisation, entitlement, provider availability and resource availability.

A connector supporting an operation does not mean the current user is permitted to execute it.

### 19\. Discovery

```text
src/discovery/
├── mod.rs
├── discovery_request.rs
├── discovery_result.rs
├── provider_discovery.rs
├── endpoint_discovery.rs
├── capability_discovery.rs
├── schema_discovery.rs
├── version_discovery.rs
├── source_inventory.rs
└── discovery_validation.rs
```

Discovery shall support authorised inspection of external systems, including migration source inventories.

Discovered endpoints and metadata shall be treated as untrusted until validated.

### 20\. Configuration

```text
src/configuration/
├── mod.rs
├── configuration_schema.rs
├── configuration_value.rs
├── configuration_revision.rs
├── configuration_validation.rs
├── configuration_resolution.rs
├── secret_reference.rs
├── deployment_binding.rs
├── organisation_binding.rs
├── book_binding.rs
└── configuration_migration.rs
```

Configuration shall be typed, versioned, extensible and scope-aware.

Secrets shall be represented by authorised references, not embedded in ordinary connector configuration.

Operational limits shall be configurable and validated against Runtime and Security requirements.

### PART IV — PROTOCOLS AND INTERNATIONAL STANDARDS

### 21\. Protocol infrastructure

```text
src/protocols/
├── mod.rs
├── protocol.rs
├── protocol_registry.rs
├── protocol_descriptor.rs
├── protocol_version.rs
├── protocol_capabilities.rs
│
├── http/
├── rest/
├── graphql/
├── grpc/
├── soap/
├── websocket/
├── server_sent_events/
├── mqtt/
├── amqp/
├── message_queue/
├── sftp/
├── file_exchange/
├── database_exchange/
├── electronic_data_interchange/
└── custom/
```

Integrations shall own protocol interoperability semantics.

Physical sockets, network servers, TLS execution, connection pools and database drivers shall remain with the appropriate transport adapters and Runtime.

### 21.1 HTTP and REST

```text
src/protocols/http/
├── mod.rs
├── request_binding.rs
├── response_binding.rs
├── header_mapping.rs
├── status_mapping.rs
├── content_negotiation.rs
└── transport_requirements.rs

src/protocols/rest/
├── mod.rs
├── resource_descriptor.rs
├── operation_mapping.rs
├── endpoint_mapping.rs
├── pagination_binding.rs
├── error_mapping.rs
└── version_binding.rs
```

### 21.2 External GraphQL

```text
src/protocols/graphql/
├── mod.rs
├── external_schema.rs
├── external_operation.rs
├── query_binding.rs
├── mutation_binding.rs
├── subscription_binding.rs
├── variable_binding.rs
├── response_mapping.rs
├── error_mapping.rs
├── capability_negotiation.rs
└── compatibility.rs
```

This directory shall own external GraphQL interoperability, not a competing public Vimbai GraphQL server.

### 21.3 Streaming protocols

```text
src/protocols/websocket/
├── mod.rs
├── connection_binding.rs
├── message_mapping.rs
└── subscription_binding.rs

src/protocols/server_sent_events/
├── mod.rs
├── event_mapping.rs
├── event_identifier.rs
└── resume_binding.rs

src/protocols/mqtt/
├── mod.rs
├── topic_mapping.rs
├── message_binding.rs
└── delivery_semantics.rs

src/protocols/amqp/
├── mod.rs
├── exchange_mapping.rs
├── queue_binding.rs
└── acknowledgement_binding.rs
```

Other protocols shall follow equivalent contracts where applicable, without duplicating transport implementation.

### 22\. International standards

```text
src/standards/
├── mod.rs
├── standard_descriptor.rs
├── standard_registry.rs
├── standard_version.rs
├── conformance_profile.rs
│
├── financial/
│   ├── mod.rs
│   ├── iso_20022/
│   │   ├── mod.rs
│   │   ├── message_binding.rs
│   │   ├── camt/
│   │   ├── pain/
│   │   └── pacs/
│   ├── iso_8583/
│   ├── ofx/
│   ├── qif/
│   ├── mt940/
│   ├── fix/
│   ├── fpml/
│   └── swift_message_binding/
│
├── business/
│   ├── mod.rs
│   ├── ubl/
│   ├── edifact/
│   ├── x12/
│   ├── peppol/
│   └── electronic_invoicing/
│
├── reporting/
│   ├── mod.rs
│   ├── xbrl/
│   ├── inline_xbrl/
│   ├── saft/
│   ├── sdmx/
│   └── regulatory_exchange/
│
└── general/
    ├── mod.rs
    ├── json/
    ├── xml/
    ├── csv/
    ├── parquet/
    └── spreadsheet_binding/
```

### 22.1 Ownership of standards

Integrations shall implement exchange-format bindings and interoperability profiles.

It shall not duplicate:

* IFRS, IPSAS or national accounting rules.

* Financial instrument definitions.

* Currency registries.

* Tax legislation.

* Actuarial calculations.

* Financial valuation.

* Economic classifications.

* Reporting calculations.

Those responsibilities belong to authoritative common, calculation and domain components.

Support for a standard shall only be advertised after applicable conformance verification.

### PART V — SCHEMAS, TRANSFORMATION AND EXCHANGE

### 23\. External schemas

```text
src/schemas/
├── mod.rs
├── external_schema.rs
├── schema_descriptor.rs
├── schema_registry.rs
├── schema_version.rs
├── schema_reference.rs
├── schema_fingerprint.rs
│
├── validation/
│   ├── mod.rs
│   ├── structural_validation.rs
│   ├── type_validation.rs
│   ├── required_fields.rs
│   └── constraint_validation.rs
│
└── evolution/
    ├── mod.rs
    ├── compatibility.rs
    ├── schema_difference.rs
    ├── migration_binding.rs
    └── version_resolution.rs
```

External schemas shall remain distinguishable from authoritative Vimbai contracts.

An external schema change shall not silently alter financial meaning.

### 24\. Transformation

```text
src/transformation/
├── mod.rs
├── transformation_plan.rs
├── transformation_context.rs
├── transformation_pipeline.rs
├── transformation_result.rs
├── transformation_revision.rs
│
├── mapping/
│   ├── mod.rs
│   ├── mapping_profile.rs
│   ├── mapping_registry.rs
│   ├── field_mapping.rs
│   ├── record_mapping.rs
│   ├── identifier_mapping.rs
│   ├── account_mapping.rs
│   ├── currency_mapping.rs
│   ├── classification_mapping.rs
│   ├── enumeration_mapping.rs
│   ├── document_mapping.rs
│   └── relationship_mapping.rs
│
├── normalization/
│   ├── mod.rs
│   ├── monetary_normalization.rs
│   ├── date_normalization.rs
│   ├── text_normalization.rs
│   ├── unit_normalization.rs
│   └── identifier_normalization.rs
│
├── expressions/
│   ├── mod.rs
│   ├── expression_contract.rs
│   ├── expression_validation.rs
│   ├── evaluation_binding.rs
│   └── execution_budget.rs
│
├── validation/
│   ├── mod.rs
│   ├── mapping_validation.rs
│   ├── completeness_validation.rs
│   ├── precision_validation.rs
│   └── semantic_binding.rs
│
└── provenance/
    ├── mod.rs
    ├── source_field_reference.rs
    ├── mapping_revision_reference.rs
    ├── transformation_evidence.rs
    ├── discarded_field_evidence.rs
    └── transformation_receipt.rs
```

Transformation shall be deterministic for identical inputs, configuration and authoritative reference data.

It shall preserve distinctions between:

* Missing values.

* Explicit null values.

* Zero values.

* Invalid values.

* Unknown values.

* Values requiring human resolution.

Transformation expressions shall not permit arbitrary unrestricted code execution.

### 25\. Monetary preservation

Integrations shall use Vimbai's authoritative monetary representation and wire precision rules.

It shall not:

* Convert monetary amounts through binary floating-point arithmetic.

* Invent exchange rates.

* Assume missing amounts are zero.

* Automatically round all currencies to two decimal places.

* Convert unknown currency pairs at `1.0`.

* Change transaction amounts without explicit transformation evidence.

For example:

| External observation               | Integration outcome                      |
| ---------------------------------- | ---------------------------------------- |
| USD 100.123456                     | Preserve exact amount                    |
| Missing currency                   | Require resolution                       |
| Unknown exchange rate              | Return rate unavailable                  |
| Invalid monetary text              | Reject or stage for correction           |
| Conflicting amount representations | Preserve evidence and reconcile          |
| Currency conversion requested      | Delegate to authoritative FX calculation |

Exchange-rate retrieval belongs to provider connectivity. Rate selection, valuation and monetary calculation remain with authoritative components.

### 26\. External references

```text
src/external_references/
├── mod.rs
├── external_identifier.rs
├── external_namespace.rs
├── external_record_reference.rs
├── internal_record_reference.rs
├── reference_binding.rs
├── reference_registry.rs
├── reference_revision.rs
├── reference_resolution.rs
├── reference_conflict.rs
└── provider_replacement_binding.rs
```

External identifiers shall be namespaced and scope-aware.

Two providers using the same transaction identifier shall not automatically refer to the same transaction.

External reference bindings shall survive authorised provider replacement and migration.

### 27\. Ingestion

```text
src/ingestion/
├── mod.rs
├── ingestion_request.rs
├── ingestion_context.rs
├── ingestion_plan.rs
├── ingestion_result.rs
│
├── sources/
│   ├── mod.rs
│   ├── api_source.rs
│   ├── stream_source.rs
│   ├── file_source.rs
│   ├── webhook_source.rs
│   └── extraction_result_source.rs
│
├── staging/
│   ├── mod.rs
│   ├── staged_record.rs
│   ├── staged_batch.rs
│   ├── staging_validation.rs
│   └── staging_checkpoint.rs
│
└── processing/
    ├── mod.rs
    ├── source_verification_binding.rs
    ├── transformation_binding.rs
    ├── duplicate_detection.rs
    ├── domain_submission.rs
    └── ingestion_receipt.rs
```

Ingestion shall not automatically convert every external observation into a committed financial transaction.

Receive external information

Verify source and authority

Preserve source evidence

Stage and validate

Transform using approved mapping

Detect duplicate observations

Submit to authoritative domain

Obtain authoritative outcome

Produce integration receipt

### 28\. Publication

```text
src/publication/
├── mod.rs
├── publication_request.rs
├── publication_context.rs
├── publication_plan.rs
├── publication_payload.rs
├── destination_reference.rs
├── disclosure_binding.rs
├── transformation_binding.rs
├── submission_binding.rs
└── publication_receipt.rs
```

Outbound publication shall require authorised disclosure, destination validation and appropriate field minimisation.

Publication shall not bypass Book isolation.

### 29\. Exchange

```text
src/exchange/
├── mod.rs
├── exchange_descriptor.rs
├── exchange_context.rs
├── exchange_contract.rs
├── exchange_direction.rs
├── exchange_session.rs
├── exchange_checkpoint.rs
│
├── inbound/
│   ├── mod.rs
│   ├── receive.rs
│   └── acknowledgement_binding.rs
│
├── outbound/
│   ├── mod.rs
│   ├── submit.rs
│   └── confirmation_binding.rs
│
└── bidirectional/
    ├── mod.rs
    ├── exchange_plan.rs
    ├── correlation.rs
    └── reconciliation_binding.rs
```

Exchange sessions shall coordinate external information transfer without becoming another internal event bus or replica synchronisation engine.

### 30\. Streaming

```text
src/streaming/
├── mod.rs
├── stream_descriptor.rs
├── stream_subscription.rs
├── stream_session.rs
├── stream_message.rs
├── stream_offset.rs
├── stream_checkpoint.rs
├── stream_ordering.rs
├── stream_watermark.rs
│
├── processing/
│   ├── mod.rs
│   ├── message_validation.rs
│   ├── duplicate_detection.rs
│   ├── transformation_binding.rs
│   └── acknowledgement_binding.rs
│
└── recovery/
    ├── mod.rs
    ├── reconnect_binding.rs
    ├── resume.rs
    ├── replay_binding.rs
    └── gap_reconciliation.rs
```

Streaming shall accommodate continuous external information including:

* Bank transaction feeds.

* Market data.

* POS observations.

* Inventory movements.

* Industrial sensors.

* Hardware measurements.

* Enterprise events.

* Government information feeds.

Ordering guarantees shall reflect the actual external protocol. The crate shall not claim global ordering when only partition-level ordering is available.

Runtime shall provide backpressure and execution resources.

### 31\. Batching

```text
src/batching/
├── mod.rs
├── batch_descriptor.rs
├── batch_plan.rs
├── batch_item.rs
├── batch_partition.rs
├── batch_checkpoint.rs
├── batch_result.rs
├── partial_failure.rs
├── batch_resume.rs
└── batch_receipt.rs
```

Batch processing shall support incremental execution, per-item outcomes, cancellation, recovery and configurable resource budgets.

A partially successful batch shall not be reported as completely successful.

### 32\. Pagination

```text
src/pagination/
├── mod.rs
├── pagination_contract.rs
├── cursor_reference.rs
├── continuation_token.rs
├── offset_binding.rs
├── page_result.rs
├── checkpoint_binding.rs
└── consistency_binding.rs
```

Pagination shall support provider-specific continuation semantics without imposing arbitrary fixed record limits.

Provider-imposed limits shall be represented explicitly.

### PART VI — EXTERNAL OPERATIONS AND RELIABILITY

### 33\. Integration orchestration

```text
src/orchestration/
├── mod.rs
├── operation_plan.rs
├── operation_context.rs
├── operation_dependencies.rs
├── operation_execution_binding.rs
├── operation_checkpoint.rs
├── operation_cancellation.rs
│
├── routing/
│   ├── mod.rs
│   ├── provider_routing.rs
│   ├── connector_routing.rs
│   ├── capability_routing.rs
│   ├── domain_routing.rs
│   └── fallback_routing.rs
│
└── coordination/
    ├── mod.rs
    ├── submission.rs
    ├── outcome_binding.rs
    ├── partial_completion.rs
    └── reconciliation_binding.rs
```

Integrations shall own coordination semantics specific to external exchanges.

Application shall own cross-domain business orchestration. Workflow shall own general workflows. Runtime shall execute and schedule work.

Fallback routing shall never silently repeat a potentially irreversible operation through another provider.

### 34\. External operations

```text
src/external_operations/
├── mod.rs
├── external_operation.rs
├── operation_identity.rs
├── operation_state.rs
├── operation_revision.rs
├── operation_history.rs
├── external_effect.rs
│
├── idempotency/
│   ├── mod.rs
│   ├── idempotency_key.rs
│   ├── request_fingerprint.rs
│   ├── duplicate_request.rs
│   └── conflicting_request.rs
│
├── acknowledgements/
│   ├── mod.rs
│   ├── transport_acknowledgement.rs
│   ├── provider_acknowledgement.rs
│   └── acknowledgement_validation.rs
│
├── receipts/
│   ├── mod.rs
│   ├── operation_receipt.rs
│   ├── provider_receipt.rs
│   ├── authoritative_result_reference.rs
│   └── receipt_verification.rs
│
└── evidence/
    ├── mod.rs
    ├── request_evidence.rs
    ├── response_evidence.rs
    ├── source_evidence.rs
    ├── outcome_evidence.rs
    └── evidence_reference.rs
```

### 35\. External operation lifecycle

Illustrative successful path and exceptional outcomes. Providers may omit intermediate acknowledgements; transitions require applicable evidence.

| State               | Meaning                                       |
| ------------------- | --------------------------------------------- |
| Prepared            | Request constructed locally                   |
| Queued              | Awaiting authorised execution                 |
| Submitted           | Sent to external system                       |
| Acknowledged        | Receipt acknowledged                          |
| Accepted            | Provider accepted operation                   |
| Completed           | Completion evidence received                  |
| Rejected            | Explicit rejection received                   |
| Indeterminate       | Outcome cannot yet be established             |
| Cancelled           | Cancellation established where applicable     |
| Partially completed | Only part of operation completed              |
| Reconciled          | Outcome verified against appropriate evidence |

External completion and internal financial commitment shall remain separate facts.

### 36\. Idempotency

The same logical operation submitted repeatedly shall not create duplicate internal effects.

Idempotency shall include:

* Stable operation identity.

* Scope-aware idempotency keys.

* Canonical request fingerprints.

* Durable outcome references.

* Detection of conflicting reuse.

* Recovery following interrupted execution.

* Provider-specific idempotency capability awareness.

Exactly-once external execution shall not be promised where the external provider does not support the necessary guarantees.

### 37\. Reconciliation

```text
src/reconciliation/
├── mod.rs
├── reconciliation_plan.rs
├── reconciliation_context.rs
├── reconciliation_result.rs
├── reconciliation_checkpoint.rs
│
├── operations/
│   ├── mod.rs
│   ├── uncertain_outcome.rs
│   ├── provider_status_query.rs
│   ├── receipt_matching.rs
│   └── completion_verification.rs
│
├── records/
│   ├── mod.rs
│   ├── external_reference_matching.rs
│   ├── missing_record.rs
│   ├── duplicate_observation.rs
│   └── conflicting_observation.rs
│
└── resolution/
    ├── mod.rs
    ├── resolution_request.rs
    ├── authoritative_domain_binding.rs
    ├── manual_review_binding.rs
    └── resolution_evidence.rs
```

Integrations shall reconcile external exchange outcomes.

Bank reconciliation, account reconciliation, settlement accounting and financial adjustments shall remain with their authoritative domains.

### 38\. Reliability

```text
src/reliability/
├── mod.rs
├── failure_classification.rs
├── timeout_requirements.rs
├── retry_requirements.rs
├── retry_classification.rs
├── provider_unavailability.rs
├── circuit_breaker_binding.rs
├── rate_limit_binding.rs
├── backpressure_binding.rs
│
├── recovery/
│   ├── mod.rs
│   ├── interrupted_operation.rs
│   ├── incomplete_exchange.rs
│   ├── incomplete_batch.rs
│   ├── incomplete_migration.rs
│   ├── uncertain_submission.rs
│   └── recovery_evidence.rs
│
└── resilience/
    ├── mod.rs
    ├── degraded_capabilities.rs
    ├── provider_failover_binding.rs
    ├── isolation_requirements.rs
    └── continuity_requirements.rs
```

A timeout shall not automatically mean that the provider failed to execute an operation.

Retry behaviour shall distinguish:

| Failure                   | Required behaviour                                     |
| ------------------------- | ------------------------------------------------------ |
| Invalid request           | Correct before retry                                   |
| Expired credentials       | Reauthorise through approved mechanisms                |
| Temporary provider outage | Defer according to policy                              |
| Rate limit                | Respect provider and Runtime requirements              |
| Uncertain external effect | Reconcile before retry                                 |
| Duplicate request         | Return existing authoritative outcome where applicable |
| Security violation        | Deny and bind to Security response                     |
| Permanent incompatibility | Suspend affected capability                            |

Failure of one provider or connector shall not bring down the entire Vimbai installation.

### PART VII — IMPORT, EXPORT AND MIGRATION

### 39\. File exchange

```text
src/file_exchange/
├── mod.rs
├── file_exchange_descriptor.rs
├── file_source.rs
├── file_destination.rs
├── file_manifest.rs
├── file_format_binding.rs
├── content_reference.rs
├── integrity_binding.rs
├── streaming_binding.rs
├── resumable_transfer_binding.rs
└── exchange_receipt.rs
```

Documents shall own document representations and lifecycle.

Books shall own encrypted Book containers.

Integrations shall coordinate authorised external exchange of those objects.

### 40\. Import

```text
src/import/
├── mod.rs
├── import_request.rs
├── import_plan.rs
├── import_context.rs
├── import_checkpoint.rs
├── import_result.rs
│
├── preparation/
│   ├── mod.rs
│   ├── source_inventory.rs
│   ├── schema_binding.rs
│   └── mapping_binding.rs
│
├── execution/
│   ├── mod.rs
│   ├── staging_binding.rs
│   ├── validation_binding.rs
│   ├── domain_submission.rs
│   └── incremental_import.rs
│
└── completion/
    ├── mod.rs
    ├── reconciliation_binding.rs
    ├── import_receipt.rs
    └── import_evidence.rs
```

Import shall support local files, external APIs, protected packages, legacy systems and authorised extraction results.

### 41\. Export

```text
src/export/
├── mod.rs
├── export_request.rs
├── export_plan.rs
├── export_context.rs
├── export_selection.rs
├── export_checkpoint.rs
│
├── preparation/
│   ├── mod.rs
│   ├── authoritative_snapshot_binding.rs
│   ├── disclosure_binding.rs
│   ├── schema_binding.rs
│   └── mapping_binding.rs
│
└── execution/
    ├── mod.rs
    ├── streaming_export.rs
    ├── incremental_export.rs
    ├── destination_binding.rs
    └── export_receipt.rs
```

Export shall use authoritative snapshots and applicable disclosure decisions.

A partial export shall be explicitly identified as partial.

### 42\. External-system migration

```text
src/migration/
├── mod.rs
├── migration_plan.rs
├── migration_context.rs
├── migration_checkpoint.rs
├── migration_revision.rs
├── migration_result.rs
│
├── discovery/
│   ├── mod.rs
│   ├── source_system.rs
│   ├── source_inventory.rs
│   ├── historical_coverage.rs
│   └── dependency_inventory.rs
│
├── mapping/
│   ├── mod.rs
│   ├── account_mapping_binding.rs
│   ├── opening_balance_binding.rs
│   ├── historical_record_binding.rs
│   ├── document_binding.rs
│   ├── relationship_binding.rs
│   └── external_reference_binding.rs
│
├── preparation/
│   ├── mod.rs
│   ├── staging_binding.rs
│   ├── validation_binding.rs
│   ├── dry_run.rs
│   └── migration_preview.rs
│
├── execution/
│   ├── mod.rs
│   ├── incremental_migration.rs
│   ├── historical_migration.rs
│   ├── domain_submission.rs
│   ├── cutover.rs
│   └── resume.rs
│
└── completion/
    ├── mod.rs
    ├── record_reconciliation.rs
    ├── balance_reconciliation_binding.rs
    ├── unresolved_items.rs
    ├── migration_evidence.rs
    └── completion_receipt.rs
```

Migration shall support gradual adoption of Vimbai without requiring organisations to immediately abandon their existing software.

### 42.1 Migration lifecycle

1

Discover existing system

2

Inventory historical records

3

Map external representations

4

Stage and validate records

5

Perform migration dry run

6

Review discrepancies

7

Obtain applicable authorisation

8

Execute through authoritative domains

9

Reconcile records and balances

10

Verify and preserve migration evidence

Historical accounting records shall not be inserted directly into Ledger Core's physical storage.

Opening balances, historical posting and accounting corrections shall follow authoritative accounting and ledger contracts.

### 43\. Multimodal and OCR+ integration

Integrations shall consume authorised extraction results from the Multimodal crate.

Supported source scenarios may include:

* Handwritten accounting books.

* Scanned receipts and invoices.

* Historical financial statements.

* Photographed documents.

* Spreadsheet records.

* Audio-derived structured information.

* Video-derived observations.

* Legacy printed reports.

OCR confidence does not establish financial validity.

Uncertain extracted information shall remain staged or subject to applicable review.

### PART VIII — SECURITY, AUTHENTICATION AND PRIVACY

### 44\. Authentication bindings

```text
src/authentication_binding/
├── mod.rs
├── external_authentication_context.rs
├── credential_reference.rs
├── credential_requirements.rs
├── credential_resolution_binding.rs
│
├── methods/
│   ├── mod.rs
│   ├── api_key_binding.rs
│   ├── oauth2_binding.rs
│   ├── openid_connect_binding.rs
│   ├── mutual_tls_binding.rs
│   ├── certificate_binding.rs
│   └── signed_request_binding.rs
│
└── lifecycle/
    ├── mod.rs
    ├── token_refresh_binding.rs
    ├── credential_rotation_binding.rs
    ├── credential_expiry.rs
    ├── revocation_binding.rs
    └── consent_revocation_binding.rs
```

External provider credentials shall be scoped to authorised connections.

Integrations shall not implement an independent password store, authentication authority, MFA engine or cryptographic key management system.

### 45\. Security bindings

```text
src/security_binding/
├── mod.rs
├── integration_security_context.rs
├── security_decision_reference.rs
├── provider_trust_binding.rs
├── source_verification_binding.rs
├── destination_verification_binding.rs
├── payload_integrity_binding.rs
├── signature_verification_binding.rs
├── replay_protection_binding.rs
├── request_protection_binding.rs
├── response_protection_binding.rs
├── network_destination_binding.rs
├── disclosure_protection_binding.rs
├── tenant_isolation_binding.rs
├── book_isolation_binding.rs
├── permission_binding.rs
├── secret_protection_binding.rs
├── quarantine_binding.rs
├── incident_binding.rs
└── security_evidence_binding.rs
```

These are integration-specific bindings, not competing security implementations.

The existing or locally developed `domains/security/SECURITY_CONTRACT.md` shall be reconciled before freezing exact interfaces.

### 45.1 Mandatory security protections

Every connector shall be treated as an independent trust boundary.

The architecture shall address:

* Malicious external payloads.

* Credential theft.

* Replay attacks.

* Unauthorised external destinations.

* Server-side request forgery.

* Cross-tenant access.

* Cross-Book disclosure.

* Schema poisoning.

* Malicious connector extensions.

* Resource exhaustion.

* Data exfiltration.

* Compromised provider responses.

* Supply-chain compromise.

* Unauthorised financial operations.

Security shall own the applicable protection policies and enforcement contracts.

### 46\. Privacy

```text
src/privacy/
├── mod.rs
├── disclosure_projection.rs
├── field_selection.rs
├── data_minimisation.rs
├── consent_reference.rs
├── processing_purpose_reference.rs
├── lawful_basis_reference.rs
├── redaction_binding.rs
├── residency_binding.rs
├── retention_binding.rs
└── cross_border_exchange_binding.rs
```

Privacy responsibilities shall be restricted to integration-specific information selection and disclosure bindings.

General data protection, legal basis determination, regulatory compliance and retention enforcement remain with authoritative components.

### 47\. Integration policies

```text
src/policies/
├── mod.rs
├── exchange_policy.rs
├── connector_usage_policy.rs
├── destination_requirements.rs
├── source_requirements.rs
├── data_selection_requirements.rs
├── transformation_requirements.rs
├── reconciliation_requirements.rs
├── freshness_requirements.rs
└── policy_revision.rs
```

Integration policies shall govern external exchange semantics only.

They shall not override Security, RBAC, ABAC, Monetization, Tenancy or financial invariants.

### PART IX — OFFLINE, DISTRIBUTED AND FEDERATED OPERATION

### 48\. Offline integrations

```text
src/offline/
├── mod.rs
├── offline_integration_context.rs
├── offline_capabilities.rs
├── deferred_operation.rs
├── deferred_validation.rs
├── durable_queue_binding.rs
├── cached_metadata_binding.rs
│
├── local_exchange/
│   ├── mod.rs
│   ├── local_network_binding.rs
│   ├── local_file_binding.rs
│   └── protected_package_binding.rs
│
└── reconnect/
    ├── mod.rs
    ├── connectivity_binding.rs
    ├── authority_revalidation.rs
    ├── deferred_submission.rs
    └── reconciliation_binding.rs
```

| Connectivity condition      | Required behaviour                  |
| --------------------------- | ----------------------------------- |
| Fully connected             | Execute authorised live exchange    |
| Offline                     | Continue eligible local operations  |
| Local network only          | Connect to authorised local systems |
| Provider unavailable        | Preserve pending operations         |
| Removable storage available | Support protected package exchange  |
| Connectivity restored       | Revalidate authority and resume     |
| External outcome uncertain  | Reconcile before repeating          |

Offline operation shall not fabricate external confirmation.

### 49\. Distributed execution bindings

```text
src/distributed_binding/
├── mod.rs
├── connector_placement_requirements.rs
├── partition_binding.rs
├── worker_ownership_binding.rs
├── lease_binding.rs
├── fencing_binding.rs
├── distributed_checkpoint_binding.rs
├── failover_binding.rs
└── distributed_recovery_binding.rs
```

Runtime shall own distributed execution, worker scheduling, leases and execution coordination.

Integrations shall declare the requirements necessary to prevent competing workers from producing conflicting external effects.

### 50\. Federation

```text
src/federation/
├── mod.rs
├── federation_descriptor.rs
├── installation_reference.rs
├── federation_registry.rs
├── federation_agreement.rs
│
├── negotiation/
│   ├── mod.rs
│   ├── capability_exchange.rs
│   ├── protocol_negotiation.rs
│   ├── schema_negotiation.rs
│   └── interoperability_contract.rs
│
├── exchange/
│   ├── mod.rs
│   ├── authorised_data_exchange.rs
│   ├── selective_exchange.rs
│   ├── receipt_binding.rs
│   └── reconciliation_binding.rs
│
└── trust/
    ├── mod.rs
    ├── installation_identity_binding.rs
    ├── trust_agreement_reference.rs
    ├── sovereignty_requirements.rs
    └── verification_binding.rs
```

Independent Vimbai installations shall be capable of authorised information exchange without requiring a central Vimbai-operated server.

Federation shall not merge unrelated organisations' ledgers or grant implicit access to their Books.

Offline Sync shall remain responsible for replication of authoritative Vimbai records.

### PART X — PERSISTENCE, CONCURRENCY AND RESOURCES

### 51\. Persistence

```text
src/persistence/
├── mod.rs
├── repository_contract.rs
├── provider_repository.rs
├── connector_repository.rs
├── connection_repository.rs
├── mapping_repository.rs
├── external_reference_repository.rs
├── operation_repository.rs
├── receipt_repository.rs
├── checkpoint_repository.rs
├── transaction_requirements.rs
└── migration_binding.rs
```

Integrations shall own the persistence semantics of its records.

Physical persistence shall reuse the database adapter.

The crate shall not introduce its own SQLite, PostgreSQL or other database engine.

### 52\. Concurrency

```text
src/concurrency/
├── mod.rs
├── operation_revision.rs
├── concurrent_submission.rs
├── concurrent_configuration.rs
├── checkpoint_consistency.rs
├── idempotency_consistency.rs
├── transaction_binding.rs
├── conflict_resolution.rs
└── fencing_requirements.rs
```

Mandatory requirements include:

* Concurrent submissions shall not produce duplicate internal effects.

* Stale configuration updates shall not overwrite newer revisions silently.

* Checkpoints shall advance consistently with processed outcomes.

* External operations shall retain recoverable intent and outcome evidence.

* Conflicting operation identities shall be detected.

* Critical operation states shall not use indiscriminate last-write-wins resolution.

### 53\. Transaction boundaries

Where an integration operation and an authoritative domain operation can participate in the same supported transaction, atomic execution should be used.

Where external effects or independent stores prevent a shared transaction, durable coordination shall be used.

Persist authorised operation intent

Submit to external system

Persist external evidence

Submit applicable domain operation

Obtain authoritative commit result

Persist final receipt or reconciliation requirement

The system shall recover correctly if execution stops between any two stages.

### 54\. Resource management

```text
src/resources/
├── mod.rs
├── connector_resource_requirements.rs
├── memory_budget_binding.rs
├── cpu_budget_binding.rs
├── storage_budget_binding.rs
├── bandwidth_budget_binding.rs
├── energy_requirements.rs
├── concurrency_budget_binding.rs
├── provider_quota_binding.rs
├── cost_observation.rs
└── resource_exhaustion.rs
```

Runtime shall own actual resource allocation and enforcement.

Integrations shall adapt to available resources.

| Deployment                 | Expected adaptation                            |
| -------------------------- | ---------------------------------------------- |
| Low-resource mobile device | Small batches and incremental processing       |
| Offline laptop             | Local staging and deferred exchange            |
| Self-hosted server         | Configured connector concurrency               |
| Enterprise cluster         | Partitioned workloads                          |
| Distributed organisation   | Scoped and independently recoverable execution |
| Large historical migration | Streaming, checkpointed processing             |

No arbitrary universal maximum record count shall be imposed.

Protocol-defined constants and provider-defined limits remain legitimate constraints.

### PART XI — EXTENSIONS, SDK AND PORTABILITY

### 55\. Extensions

```text
src/extensions/
├── mod.rs
├── extension_descriptor.rs
├── extension_manifest.rs
├── extension_registry.rs
├── extension_version.rs
├── capability_declaration.rs
├── permission_requirements.rs
├── signature_binding.rs
│
├── lifecycle/
│   ├── mod.rs
│   ├── installation_binding.rs
│   ├── activation_binding.rs
│   ├── upgrade_binding.rs
│   ├── suspension_binding.rs
│   └── retirement_binding.rs
│
└── isolation/
    ├── mod.rs
    ├── sandbox_requirements.rs
    ├── runtime_binding.rs
    ├── network_requirements.rs
    └── resource_requirements.rs
```

Third-party connectors shall be independently maintainable.

They shall not receive unrestricted filesystem, network, database or Book access.

Runtime and Security shall enforce extension isolation.

### 56\. Connector SDK

```text
sdk/
├── README.md
├── CONNECTOR-SDK-CONTRACT.md
├── CONNECTOR-DEVELOPMENT.md
├── CONNECTOR-CERTIFICATION.md
├── CONNECTOR-PACKAGING.md
├── CONNECTOR-SECURITY.md
├── CONNECTOR-VERSIONING.md
│
├── templates/
│   ├── inbound_connector/
│   ├── outbound_connector/
│   ├── bidirectional_connector/
│   ├── streaming_connector/
│   └── file_connector/
│
├── manifests/
├── conformance/
└── examples/
```

The SDK shall expose documented connector contracts without duplicating their authoritative implementation.

An independently developed connector should be able to declare:

```yaml
connector:
  identifier: example.external.connector
  version: "1.0.0"
  contract_version: "1"

capabilities:
  - external.records.read
  - external.records.import

directions:
  - inbound

authentication:
  credential_reference_required: true

execution:
  network_access_required: true
  resumable: true

security:
  scoped_access_required: true
  unrestricted_book_access: false
```

This is an illustrative proposed manifest, not an existing frozen Vimbai schema.

### 57\. Portability

```text
src/portability/
├── mod.rs
├── integration_package.rs
├── configuration_export.rs
├── configuration_import.rs
├── mapping_export.rs
├── mapping_import.rs
├── external_reference_export.rs
├── provider_replacement.rs
├── deployment_migration.rs
└── compatibility_validation.rs
```

Users shall be able to migrate integration configurations between authorised deployments.

Portable configurations shall exclude plaintext credentials, active session tokens and unrelated organisational information.

Provider replacement shall preserve historical provenance and external reference associations.

### 58\. Simulation

```text
src/simulation/
├── mod.rs
├── simulation_context.rs
├── simulated_provider.rs
├── simulated_connector.rs
├── dry_run_plan.rs
├── simulated_response.rs
├── failure_scenario.rs
├── replay_fixture.rs
└── simulation_result.rs
```

Simulation shall be clearly separated from production execution.

Simulated records and receipts shall never be presented as real financial commitments.

### 59\. Connector verification

```text
src/verification/
├── mod.rs
├── connector_conformance.rs
├── protocol_conformance.rs
├── schema_conformance.rs
├── transformation_conformance.rs
├── interoperability_verification.rs
├── receipt_verification.rs
├── recovery_verification.rs
├── compatibility_verification.rs
└── certification_evidence.rs
```

Connector certification shall require actual verification evidence.

Registration or successful compilation alone shall not establish conformance.

### PART XII — VIMBAI COMPONENT INTEGRATION

### 60\. Integration bindings

```text
src/integration/
├── mod.rs
├── application/
├── ledger/
├── accounting/
├── banking/
├── payments/
├── taxation/
├── reporting/
├── documents/
├── multimodal/
├── books/
├── tenancy/
├── platform_identity/
├── domain_identity/
├── access_control/
├── security/
├── compliance/
├── audit/
├── events/
├── webhooks/
├── notifications/
├── alerts/
├── cache/
├── admin/
├── monetization/
├── workflow/
├── automation/
├── intelligence/
├── offline_sync/
├── runtime/
└── database/
```

These are candidate contract bindings. They shall not automatically become direct Cargo dependencies.

Application-level composition shall prevent circular dependencies and prohibited domain-to-domain coupling.

Existing binding implementations shall be reused instead of creating redundant wrappers.

### 61\. Ledger Core integration

```text
src/integration/ledger/
├── mod.rs
├── ledger_operation_reference.rs
├── authoritative_commit_reference.rs
├── ledger_checkpoint_reference.rs
├── financial_outcome_binding.rs
└── ledger_evidence_binding.rs
```

Integrations shall not implement:

* Double-entry accounting.

* Journal balancing.

* Account balance computation.

* Ledger hash chains.

* Ledger transaction storage.

* Reversals.

* Posting rules.

* Accounting period enforcement.

* Ledger integrity verification algorithms.

It shall consume authoritative outcomes and references.

### 62\. Accounting integration

Accounting shall remain responsible for financial recognition and interpretation.

An imported invoice, bank observation, purchase order or payroll result shall be submitted through the applicable authoritative application and domain contracts.

Integrations shall support continuous financial processing without requiring users to wait for accounting period closure before accessing authoritative statements.

The accounting and reporting components remain responsible for statement generation.

### 63\. Payments and banking

External financial provider

Executes and settles payments independently

Vimbai Integrations

Authorised exchange of records and settlement evidence

Banking and Payments domains

Financial observations and applicable domain records

Accounting and Ledger Core

Authorised financial recognition and commitment

Consistent with Vimbai's noncustodial direction, Integrations shall not introduce customer fund custody, payment clearing, autonomous money transfers or an independent banking ledger.

Provider connectivity does not authorise Vimbai to become a money-transfer service.

### 64\. Books integration

The architecture shall support every approved Book type without hardcoding type-specific integration engines.

This includes the proposed Personal, Household, Family, Community, Sole Trader, Partnership, Company, Cooperative, Nonprofit, Foundation, Trust, Estate, Government, Municipality, Financial Institution, International Organisation and custom Book types.

Book-specific integration availability shall be determined by:

* Applicable Book capabilities.

* Configuration.

* Entitlements.

* User permissions.

* Security decisions.

* Provider capabilities.

* Deployment conditions.

### 64.1 Encrypted containers

Integrations shall accommodate authorised exchange of the proposed Vimbai formats:

| Format     | Proposed purpose                            |
| ---------- | ------------------------------------------- |
| .vbook     | Encrypted Book                              |
| .vbooks    | Collection of independently protected Books |
| .vbackup   | Protected backup                            |
| .vdelta    | Protected incremental changes               |
| .vdoc      | Protected document                          |
| .vtemplate | Protected template                          |

Books and Documents shall own their respective format semantics and protection contracts.

Integrations shall not create a competing encrypted Book format.

External cloud providers should be able to store protected packages without receiving their decryption keys.

### 65\. Documents integration

The crate shall accommodate external exchange across all previously discussed document families.

```text
src/integration/documents/
├── mod.rs
├── document_reference.rs
├── document_revision_reference.rs
├── document_import_binding.rs
├── document_export_binding.rs
├── attachment_exchange_binding.rs
├── document_provenance_binding.rs
└── document_verification_binding.rs
```

Applicable document families include commercial, procurement, accounting, inventory, payroll, legal, governance, taxation, banking, assets, budgeting, manufacturing, logistics, insurance, audit, project, government, nonprofit, personal and general administrative documents.

Documents shall remain authoritative for document lifecycle, revisions, signatures, retention and representation.

### 66\. Events and webhooks

Events shall own internal event publication and distribution.

Webhooks shall own webhook delivery and applicable transport lifecycle.

Integrations shall own provider-specific interpretation and mapping of externally exchanged information.

```text
src/integration/events/
├── mod.rs
├── event_publication_binding.rs
├── event_subscription_binding.rs
└── event_correlation.rs

src/integration/webhooks/
├── mod.rs
├── inbound_webhook_binding.rs
├── outbound_webhook_binding.rs
├── provider_payload_mapping.rs
└── delivery_receipt_binding.rs
```

No competing event bus or webhook delivery engine shall be created.

### 67\. Intelligence integration

Integrations may supply authoritative observations to Vimbai Intelligence for applicable analysis.

Examples include duplicate external observations, schema changes, unresolved mappings, migration discrepancies and stale provider information.

Intelligence shall own reasoning and recommendations.

Integrations shall not create a competing intelligence engine or introduce unapproved industry-specific warning systems.

### 68\. Monetization integration

Integrations shall consume authoritative entitlement decisions.

It shall not independently define subscription prices, billing rules or Book entitlements.

A connector being installed or technically available does not establish commercial entitlement.

### PART XIII — ADMINISTRATION AND OBSERVABILITY

### 69\. Administration

```text
src/administration/
├── mod.rs
├── connector_administration.rs
├── connection_administration.rs
├── provider_administration.rs
├── mapping_administration.rs
├── configuration_administration.rs
├── suspension_request.rs
├── retirement_request.rs
└── administrative_evidence_binding.rs
```

The crate shall own connector-specific administrative operations.

Platform Admin shall remain authoritative for general administrative control-plane semantics.

### 70\. Observability

```text
src/observability/
├── mod.rs
├── integration_observation.rs
├── operation_metrics.rs
├── connector_metrics.rs
├── provider_metrics.rs
├── throughput_metrics.rs
├── latency_metrics.rs
├── failure_metrics.rs
├── resource_observations.rs
├── cost_observations.rs
│
└── health/
    ├── mod.rs
    ├── connector_health.rs
    ├── provider_health.rs
    ├── health_evidence.rs
    └── freshness.rs
```

Health information shall be based on actual observations.

An unavailable, stale or unverified provider shall not be reported as healthy without evidence.

Logs and metrics shall not expose credentials, financial payloads or sensitive personal information.

### 71\. Diagnostics

```text
src/diagnostics/
├── mod.rs
├── diagnostic_context.rs
├── diagnostic_code.rs
├── configuration_diagnostics.rs
├── connection_diagnostics.rs
├── schema_diagnostics.rs
├── transformation_diagnostics.rs
├── operation_diagnostics.rs
├── recovery_diagnostics.rs
└── redacted_diagnostic_projection.rs
```

Diagnostics shall provide actionable, appropriately redacted explanations.

User-facing diagnostic messages shall support internationalisation and accessibility.

### 72\. Integration events

```text
src/events/
├── mod.rs
├── integration_registered.rs
├── connector_activated.rs
├── connector_suspended.rs
├── connection_authorised.rs
├── connection_revoked.rs
├── operation_submitted.rs
├── operation_completed.rs
├── operation_indeterminate.rs
├── operation_reconciled.rs
├── migration_completed.rs
└── provider_retired.rs
```

These modules shall define integration-specific event semantics.

Publication and delivery shall reuse Platform Events.

### 73\. Workloads

```text
src/workloads/
├── mod.rs
├── workload_descriptor.rs
├── polling_workload.rs
├── streaming_workload.rs
├── import_workload.rs
├── export_workload.rs
├── migration_workload.rs
├── reconciliation_workload.rs
├── recovery_workload.rs
└── resource_requirements.rs
```

Workloads shall declare execution requirements.

Runtime shall schedule, execute, cancel, isolate and recover the actual work.

### PART XIV — EXISTING GRAPHQL RESTRUCTURING

### 74\. Migration of `graphql.rs`

The existing file shall be treated as a legacy compatibility implementation.

Proposed transitional structure:

```text
src/
├── graphql.rs
│
├── compatibility/
│   ├── mod.rs
│   ├── legacy_graphql/
│   │   ├── mod.rs
│   │   ├── request_mapping.rs
│   │   ├── response_mapping.rs
│   │   ├── operation_mapping.rs
│   │   └── error_mapping.rs
│   ├── legacy_exports.rs
│   ├── contract_compatibility.rs
│   └── deprecation.rs
│
└── protocols/
    └── graphql/
```

Public GraphQL serving shall be reconciled with Gateway and Wire ownership before relocation.

The production GraphQL server should use an appropriate standards-conformant implementation rather than expand the current incomplete custom parser into another independent framework.

### 75\. Existing query reconciliation

| Existing GraphQL query | Authoritative destination                     |
| ---------------------- | --------------------------------------------- |
| accounts               | Accounting and ledger services                |
| account                | Accounting and ledger services                |
| journal_entries        | Ledger services                               |
| journal_entry          | Ledger services                               |
| transactions           | Applicable authoritative transaction services |
| financial_statements   | Accounting and Reporting                      |
| budgets                | Budgeting                                     |
| alerts                 | Alerts                                        |
| notifications          | Notifications                                 |
| currencies             | Authoritative common currency definitions     |
| exchange_rate          | Authoritative FX and market-data contracts    |
| health                 | Runtime and applicable health evidence        |

The actual destination interfaces shall be verified against existing application and gateway consumers.

### 76\. Existing mutation reconciliation

| Existing mutation      | Required destination                         |
| ---------------------- | -------------------------------------------- |
| create_account         | Authoritative account creation               |
| update_account         | Authoritative account management             |
| create_journal_entry   | Accounting and Ledger Core                   |
| create_transaction     | Applicable authoritative transaction service |
| convert_currency       | Authoritative FX calculation                 |
| acknowledge_alert      | Alerts                                       |
| resolve_alert          | Alerts                                       |
| mark_notification_read | Notifications                                |

Every successful state-changing mutation shall return evidence of the actual authoritative result.

### 77\. Unsafe compatibility retirement

The following shall not remain production behaviours:

* Fabricated account identifiers.

* Fabricated transaction identifiers.

* Fabricated journal identifiers.

* False successful mutations.

* Fixed financial sample records.

* Ignored filters.

* Hardcoded exchange-rate tables.

* Unknown exchange-rate fallback.

* Lossy financial numeric conversion.

* Unverified health status.

* Unsafe textual variable substitution.

* Unbounded recursive parsing.

Legacy sample behaviour may remain in explicitly isolated simulation fixtures where needed for historical compatibility testing.

### 78\. GraphQL acceptance requirements

The production GraphQL path shall support appropriate schema validation, typed variables, aliases, fragments, operation selection, Unicode handling, field authorisation, resource budgets, pagination and structured errors.

Subscriptions shall only be advertised once implemented through appropriate event and transport bindings.

### PART XV — DATA MODEL AND INVARIANTS

### 79\. Authoritative integration records

| Record                 | Purpose                                  |
| ---------------------- | ---------------------------------------- |
| Integration descriptor | Registered integration identity          |
| Provider descriptor    | External provider definition             |
| Connector descriptor   | Connector implementation contract        |
| Connection             | Scoped external association              |
| Configuration revision | Versioned connection settings            |
| Mapping profile        | External transformation definition       |
| External reference     | External-to-internal record association  |
| External operation     | Durable external operation state         |
| Operation receipt      | Evidence of operation outcome            |
| Exchange checkpoint    | Recoverable exchange progress            |
| Migration plan         | Approved migration definition            |
| Migration checkpoint   | Recoverable migration progress           |
| Reconciliation case    | Unresolved external outcome              |
| Federation agreement   | Authorised installation interoperability |
| Certification evidence | Verified connector conformance           |

These are logical models. Physical database representations shall be reconciled with existing storage conventions.

### 80\. Fundamental invariants

| Identifier  | Mandatory invariant                                 |
| ----------- | --------------------------------------------------- |
| INT-INV-001 | No fabricated financial commitment                  |
| INT-INV-002 | No unauthorised external exchange                   |
| INT-INV-003 | No cross-tenant data leakage                        |
| INT-INV-004 | No unauthorised cross-Book access                   |
| INT-INV-005 | Exact monetary preservation                         |
| INT-INV-006 | No invented exchange rates                          |
| INT-INV-007 | Stable external operation identity                  |
| INT-INV-008 | Conflicting idempotency reuse rejected              |
| INT-INV-009 | External provenance preserved                       |
| INT-INV-010 | Transformation revision traceable                   |
| INT-INV-011 | Unknown values not silently converted               |
| INT-INV-012 | External completion distinct from ledger commitment |
| INT-INV-013 | Uncertain effects remain explicitly uncertain       |
| INT-INV-014 | Recoverable operation intent                        |
| INT-INV-015 | Recoverable checkpoints                             |
| INT-INV-016 | No plaintext credential persistence                 |
| INT-INV-017 | Authoritative security decisions respected          |
| INT-INV-018 | Provider registration does not grant trust          |
| INT-INV-019 | Connector installation does not grant access        |
| INT-INV-020 | Entitlement does not establish authorisation        |
| INT-INV-021 | Simulation distinct from production                 |
| INT-INV-022 | Partial completion explicitly represented           |
| INT-INV-023 | No unsupported conformance claims                   |
| INT-INV-024 | Provider failure remains isolated                   |
| INT-INV-025 | No silent destructive migration                     |
| INT-INV-026 | External schema evolution explicitly managed        |
| INT-INV-027 | Stale health evidence not reported as current       |
| INT-INV-028 | No direct bypass of authoritative domains           |
| INT-INV-029 | Critical conflicts not silently overwritten         |
| INT-INV-030 | Vimbai remains independently usable                 |

### 81\. Error model

`src/error.rs` shall expose typed integration errors.

Candidate categories:

```text
InvalidIntegration
UnknownProvider
UnknownConnector
UnknownConnection
UnsupportedCapability
UnsupportedProtocol
UnsupportedVersion
IncompatibleSchema
InvalidMapping
MissingRequiredField
InvalidMonetaryAmount
UnavailableExchangeRate
UnauthorisedOperation
EntitlementRequired
CredentialUnavailable
CredentialExpired
ProviderUnavailable
ProviderRejected
RateLimited
ResourceExhausted
DuplicateOperation
IdempotencyConflict
ConcurrentModification
UncertainOutcome
PartialCompletion
ReconciliationRequired
IntegrityFailure
MigrationIncomplete
CompatibilityFailure
```

Error names shall be reconciled with existing shared error contracts.

Errors shall distinguish retryable, permanent, security-related and indeterminate outcomes.

### PART XVI — DECLARATIVE ASSETS AND SPECIFICATIONS

### 82\. Catalog

```text
catalog/
├── README.md
├── providers/
├── connector_descriptors/
├── protocol_profiles/
├── capability_definitions/
├── schema_profiles/
├── mapping_profiles/
├── standard_profiles/
├── configuration_schemas/
├── migration_profiles/
├── error_codes/
└── message_catalogues/
```

Catalog assets shall be versioned and validated.

Provider-specific data shall not require modification of core integration algorithms.

### 83\. Published contracts

```text
contracts/
├── README.md
├── connector/
├── provider/
├── connection/
├── capability/
├── transformation/
├── exchange/
├── external_operation/
├── receipt/
├── reconciliation/
├── migration/
├── federation/
├── extension/
└── compatibility/
```

If equivalent contracts already exist in Vimbai's repository-level `contracts/`, these directories shall reference those authoritative contracts rather than duplicate them.

### 84\. Formal specifications

```text
specifications/
├── CONNECTOR-SPECIFICATION.md
├── PROVIDER-SPECIFICATION.md
├── CONNECTION-SPECIFICATION.md
├── CAPABILITY-NEGOTIATION.md
├── SCHEMA-EVOLUTION.md
├── TRANSFORMATION-SPECIFICATION.md
├── EXTERNAL-OPERATION-STATE-MACHINE.md
├── IDEMPOTENCY-SPECIFICATION.md
├── RECEIPT-SPECIFICATION.md
├── RECONCILIATION-SPECIFICATION.md
├── STREAMING-SPECIFICATION.md
├── MIGRATION-SPECIFICATION.md
├── FEDERATION-SPECIFICATION.md
├── EXTENSION-MANIFEST.md
└── INTEROPERABILITY-SPECIFICATION.md
```

Specifications shall define normative semantics independently of a particular database or transport implementation.

### PART XVII — VERIFICATION INFRASTRUCTURE

### 85\. Tests

```text
tests/
├── unit/
│   ├── registry/
│   ├── providers/
│   ├── connectors/
│   ├── connections/
│   ├── capabilities/
│   ├── schemas/
│   ├── transformation/
│   ├── external_references/
│   ├── external_operations/
│   └── reconciliation/
│
├── integration/
│   ├── application/
│   ├── ledger/
│   ├── accounting/
│   ├── security/
│   ├── identity/
│   ├── access_control/
│   ├── tenancy/
│   ├── books/
│   ├── documents/
│   ├── events/
│   ├── webhooks/
│   ├── runtime/
│   └── database/
│
├── conformance/
│   ├── connectors/
│   ├── protocols/
│   ├── standards/
│   ├── schemas/
│   └── receipts/
│
├── interoperability/
├── financial_integrity/
├── security/
├── privacy/
├── concurrency/
├── offline/
├── distributed/
├── federation/
├── recovery/
├── fault_injection/
├── property/
├── fuzz/
├── migration/
├── compatibility/
├── accessibility/
└── scale/
```

Test directory entry points shall be wired into Cargo or the approved workspace verification infrastructure so that nested tests are actually executed.

### 86\. Critical verification scenarios

| Scenario                                  | Expected result                      |
| ----------------------------------------- | ------------------------------------ |
| Unknown currency conversion               | Explicit refusal                     |
| Repeated import                           | No duplicate internal effect         |
| Repeated operation with different payload | Idempotency conflict                 |
| Provider timeout after possible execution | Indeterminate outcome                |
| Crash after external submission           | Recover and reconcile                |
| Invalid financial amount                  | Reject or stage                      |
| Unauthorised Book access                  | Denied                               |
| Cross-tenant connector access             | Denied                               |
| Revoked provider consent                  | Exchange prevented                   |
| Malicious destination                     | Security protection applied          |
| Provider schema changes                   | Compatibility validation             |
| Interrupted historical migration          | Resume safely                        |
| Partial batch failure                     | Per-item outcomes                    |
| Provider outage                           | Unrelated integrations continue      |
| Runtime resource exhaustion               | Controlled deferral or failure       |
| Simulated financial mutation              | Never presented as committed         |
| GraphQL mutation success                  | Actual authoritative result required |

### 87\. Benchmarks

```text
benches/
├── registry_lookup.rs
├── capability_resolution.rs
├── schema_validation.rs
├── transformation_throughput.rs
├── monetary_mapping.rs
├── external_reference_resolution.rs
├── streaming_ingestion.rs
├── batch_processing.rs
├── migration_throughput.rs
├── reconciliation.rs
├── idempotency_resolution.rs
└── concurrent_operations.rs
```

Performance claims shall be supported by reproducible benchmark evidence.

The design shall not invent throughput or latency guarantees before measurement.

### 88\. Fixtures

```text
fixtures/
├── providers/
├── connectors/
├── schemas/
├── mappings/
├── protocols/
├── financial_messages/
├── business_documents/
├── historical_records/
├── malformed_payloads/
├── malicious_payloads/
├── duplicate_observations/
├── uncertain_outcomes/
├── migration/
├── federation/
└── legacy_graphql/
```

Fixtures shall contain synthetic or appropriately authorised information.

Production credentials and private customer data shall not be committed.

### 89\. Examples

```text
examples/
├── register_connector.rs
├── configure_connection.rs
├── import_bank_statement.rs
├── import_external_records.rs
├── export_authorised_records.rs
├── stream_external_observations.rs
├── resume_interrupted_import.rs
├── reconcile_external_operation.rs
├── migrate_legacy_system.rs
├── exchange_protected_book.rs
└── federated_exchange.rs
```

Examples shall use real implemented contracts and shall not advertise nonexistent functionality.

### PART XVIII — COMPLETE DOCUMENTATION ARCHITECTURE

### 90\. Root documents

| Document                 | Required contents                                            |
| ------------------------ | ------------------------------------------------------------ |
| AGENTS.md                | Crate-specific engineering and ownership rules               |
| Cargo.toml               | Package identity and justified dependencies                  |
| README.md                | Purpose, supported capabilities, usage and limitations       |
| INTEGRATIONS-DESIGN.md   | Comprehensive master architecture                            |
| INTEGRATIONS-CONTRACT.md | Normative interfaces, invariants and acceptance requirements |
| CHANGELOG.md             | Design, implementation and compatibility changes             |

### 91\. Specialized design documents

```text
docs/
├── RESPONSIBILITY_BOUNDARIES.md
├── DEPENDENCY_CONTRACT.md
├── DATA_MODEL.md
├── INVARIANTS.md
├── REGISTRY_MODEL.md
├── PROVIDER_MODEL.md
├── CONNECTOR_MODEL.md
├── CONNECTOR_SDK.md
├── CONNECTOR_DEVELOPMENT.md
├── CONNECTOR_CERTIFICATION.md
├── CONNECTION_LIFECYCLE.md
├── CAPABILITY_NEGOTIATION.md
├── DISCOVERY.md
├── CONFIGURATION.md
├── PROTOCOLS.md
├── INTEROPERABILITY.md
├── FINANCIAL_STANDARDS.md
├── BUSINESS_STANDARDS.md
├── SCHEMA_EVOLUTION.md
├── SCHEMA_MAPPING.md
├── TRANSFORMATION.md
├── MONETARY_PRESERVATION.md
├── EXTERNAL_REFERENCES.md
├── INGESTION.md
├── PUBLICATION.md
├── EXCHANGE.md
├── STREAMING.md
├── BATCH_PROCESSING.md
├── PAGINATION.md
├── ORCHESTRATION.md
├── EXTERNAL_OPERATIONS.md
├── IDEMPOTENCY.md
├── RECEIPTS.md
├── RECONCILIATION.md
├── FILE_EXCHANGE.md
├── IMPORT.md
├── EXPORT.md
├── MIGRATION.md
├── AUTHENTICATION_BINDING.md
├── CREDENTIAL_PROTECTION.md
├── SECURITY_INTEGRATION.md
├── PRIVACY.md
├── ACCESS_CONTROL_INTEGRATION.md
├── IDENTITY_INTEGRATION.md
├── TENANCY_INTEGRATION.md
├── BOOKS_INTEGRATION.md
├── DOCUMENTS_INTEGRATION.md
├── MULTIMODAL_INTEGRATION.md
├── LEDGER_INTEGRATION.md
├── ACCOUNTING_INTEGRATION.md
├── BANKING_INTEGRATION.md
├── PAYMENTS_INTEGRATION.md
├── COMPLIANCE_INTEGRATION.md
├── AUDIT_INTEGRATION.md
├── EVENTS_INTEGRATION.md
├── WEBHOOKS_INTEGRATION.md
├── MONETIZATION_INTEGRATION.md
├── INTELLIGENCE_INTEGRATION.md
├── APPLICATION_INTEGRATION.md
├── RUNTIME_INTEGRATION.md
├── DATABASE_INTEGRATION.md
├── OFFLINE_INTEGRATION.md
├── DISTRIBUTED_INTEGRATION.md
├── FEDERATION.md
├── CONCURRENCY.md
├── PERSISTENCE.md
├── RELIABILITY.md
├── RECOVERY.md
├── RESOURCE_MANAGEMENT.md
├── EXTENSIONS.md
├── SANDBOX_INTEGRATION.md
├── PORTABILITY.md
├── SIMULATION.md
├── ADMINISTRATION.md
├── OBSERVABILITY.md
├── DIAGNOSTICS.md
├── GRAPHQL_MIGRATION.md
├── COMPATIBILITY.md
├── PERFORMANCE.md
├── VERIFICATION.md
├── IMPLEMENTATION_PLAN.md
└── READINESS.md
```

### 92\. Architecture documents

```text
docs/architecture/
├── SYSTEM_CONTEXT.md
├── COMPONENT_ARCHITECTURE.md
├── DEPENDENCY_GRAPH.md
├── TRUST_BOUNDARIES.md
├── CONNECTOR_ARCHITECTURE.md
├── PROVIDER_ARCHITECTURE.md
├── CONNECTION_ARCHITECTURE.md
├── PROTOCOL_ARCHITECTURE.md
├── TRANSFORMATION_ARCHITECTURE.md
├── EXCHANGE_ARCHITECTURE.md
├── EXTERNAL_OPERATION_ARCHITECTURE.md
├── RECONCILIATION_ARCHITECTURE.md
├── MIGRATION_ARCHITECTURE.md
├── STREAMING_ARCHITECTURE.md
├── PERSISTENCE_ARCHITECTURE.md
├── CONCURRENCY_ARCHITECTURE.md
├── OFFLINE_ARCHITECTURE.md
├── DISTRIBUTED_ARCHITECTURE.md
├── FEDERATION_ARCHITECTURE.md
├── EXTENSION_ARCHITECTURE.md
├── RESOURCE_ARCHITECTURE.md
└── FAILURE_ISOLATION_ARCHITECTURE.md
```

These documents shall describe component relationships, data flows, trust boundaries, execution boundaries and architectural decisions.

### 93\. Subsystem documents

```text
docs/subsystems/
├── FOUNDATION.md
├── CONTRACTS.md
├── REGISTRY.md
├── PROVIDERS.md
├── CONNECTORS.md
├── CONNECTIONS.md
├── CAPABILITIES.md
├── DISCOVERY.md
├── CONFIGURATION.md
├── PROTOCOLS.md
├── AUTHENTICATION_BINDING.md
├── SCHEMAS.md
├── STANDARDS.md
├── TRANSFORMATION.md
├── EXTERNAL_REFERENCES.md
├── INGESTION.md
├── PUBLICATION.md
├── EXCHANGE.md
├── STREAMING.md
├── BATCHING.md
├── PAGINATION.md
├── ORCHESTRATION.md
├── EXTERNAL_OPERATIONS.md
├── RECONCILIATION.md
├── FILE_EXCHANGE.md
├── IMPORT.md
├── EXPORT.md
├── MIGRATION.md
├── OFFLINE.md
├── FEDERATION.md
├── DISTRIBUTED_BINDING.md
├── SECURITY_BINDING.md
├── PRIVACY.md
├── POLICIES.md
├── PERSISTENCE.md
├── CONCURRENCY.md
├── RELIABILITY.md
├── RESOURCES.md
├── EXTENSIONS.md
├── PORTABILITY.md
├── SIMULATION.md
├── VERIFICATION.md
├── ADMINISTRATION.md
├── OBSERVABILITY.md
├── DIAGNOSTICS.md
├── INTEGRATION.md
├── EVENTS.md
├── WORKLOADS.md
└── COMPATIBILITY.md
```

Each subsystem document shall define its internal architecture, ownership, interfaces, dependencies, invariants and verification obligations.

### 94\. Per-file component documentation

The component documentation directory shall recursively mirror the approved source structure.

```text
docs/components/
├── lib.md
├── graphql.md
├── error.md
├── result.md
│
├── foundation/
│   ├── README.md
│   ├── mod.md
│   ├── integration_id.md
│   ├── provider_id.md
│   ├── connector_id.md
│   └── connection_id.md
│
├── connectors/
│   ├── README.md
│   ├── mod.md
│   ├── connector.md
│   ├── connector_descriptor.md
│   ├── connector_registry.md
│   ├── connector_factory.md
│   │
│   └── lifecycle/
│       ├── README.md
│       ├── mod.md
│       ├── registration.md
│       ├── configuration.md
│       ├── activation.md
│       ├── suspension.md
│       ├── upgrade.md
│       └── retirement.md
│
├── transformation/
│   ├── README.md
│   ├── transformation_plan.md
│   ├── transformation_pipeline.md
│   │
│   └── mapping/
│       ├── README.md
│       ├── field_mapping.md
│       ├── account_mapping.md
│       ├── currency_mapping.md
│       └── relationship_mapping.md
│
└── ...
```

The ellipsis represents the remaining recursive documentation mirror, not permission to omit documentation for approved files.

### 95\. Mandatory per-file documentation standard

Every implementation file shall have a corresponding design contract containing:

* File identity and path.

* Implementation status.

* Purpose.

* Authoritative ownership.

* Scope.

* Explicit non-responsibilities.

* Dependencies.

* Consumers.

* Public interfaces.

* Internal interfaces.

* Input requirements.

* Output guarantees.

* Preconditions.

* Postconditions.

* Invariants.

* Data models.

* Algorithms.

* State transitions.

* Persistence requirements.

* Atomicity requirements.

* Concurrency requirements.

* Idempotency requirements.

* Determinism requirements.

* Security requirements.

* Privacy requirements.

* Offline behaviour.

* Resource and scalability requirements.

* Failure and recovery semantics.

* Compatibility requirements.

* Observability requirements.

* Verification and acceptance criteria.

* Traceability and readiness evidence.

Nonapplicable sections shall be explicitly justified rather than filled with generic text.

### 96\. Operational documentation

```text
docs/operations/
├── REGISTER_CONNECTOR.md
├── CONFIGURE_CONNECTION.md
├── AUTHORISE_CONNECTION.md
├── ROTATE_PROVIDER_CREDENTIALS.md
├── SUSPEND_CONNECTOR.md
├── REVOKE_CONNECTION.md
├── UPGRADE_CONNECTOR.md
├── RETIRE_PROVIDER.md
├── REPLACE_PROVIDER.md
├── IMPORT_RECORDS.md
├── EXPORT_RECORDS.md
├── MIGRATE_EXTERNAL_SYSTEM.md
├── RESUME_INTERRUPTED_MIGRATION.md
├── RECONCILE_UNCERTAIN_OPERATION.md
├── RECOVER_INTERRUPTED_EXCHANGE.md
├── HANDLE_PROVIDER_OUTAGE.md
├── HANDLE_SCHEMA_CHANGE.md
├── CONFIGURE_FEDERATION.md
├── VERIFY_CONNECTOR.md
└── INCIDENT_RESPONSE_BINDING.md
```

Operational documents shall contain prerequisites, authorisation requirements, procedures, expected outcomes, failure handling and verification steps.

### 97\. Evidence documentation

```text
docs/evidence/
├── REPOSITORY_BASELINE.md
├── REQUIREMENTS_TRACEABILITY.md
├── OWNERSHIP_VERIFICATION.md
├── DEPENDENCY_VERIFICATION.md
├── CONNECTOR_CONFORMANCE.md
├── PROTOCOL_CONFORMANCE.md
├── SCHEMA_CONFORMANCE.md
├── FINANCIAL_INTEGRITY.md
├── SECURITY_VERIFICATION.md
├── PRIVACY_VERIFICATION.md
├── CONCURRENCY_VERIFICATION.md
├── OFFLINE_VERIFICATION.md
├── RECOVERY_VERIFICATION.md
├── INTEROPERABILITY_VERIFICATION.md
├── MIGRATION_VERIFICATION.md
├── PERFORMANCE_EVIDENCE.md
├── COMPATIBILITY_VERIFICATION.md
└── READINESS_ASSESSMENT.md
```

Evidence documents shall contain actual results, commit references, test identifiers, environment descriptions and known limitations.

They shall not claim that planned tests have passed.

### 98\. Documentation traceability

Repository governance and ADRs

INTEGRATIONS-DESIGN.md

INTEGRATIONS-CONTRACT.md

Subsystem and architecture documents

Per-file implementation contracts

Implementation

Tests and verification

Evidence linked to commit

Readiness assessment

Specialized documents shall elaborate their assigned requirements rather than introduce competing normative definitions.

### PART XIX — IMPLEMENTATION PLAN

### 99\. Dependency-first implementation sequence

| Phase | Work                                              |
| ----- | ------------------------------------------------- |
| 1     | Complete repository and governance discovery      |
| 2     | Reconcile GraphQL consumers and ownership         |
| 3     | Eliminate fabricated financial mutation success   |
| 4     | Eliminate invented currency conversions           |
| 5     | Enforce authenticated and authorised execution    |
| 6     | Establish foundation and canonical contracts      |
| 7     | Implement registry infrastructure                 |
| 8     | Implement provider management                     |
| 9     | Implement connector management                    |
| 10    | Implement scoped connection management            |
| 11    | Implement capability negotiation                  |
| 12    | Implement configuration and discovery             |
| 13    | Establish authentication and Security bindings    |
| 14    | Implement external schemas and evolution          |
| 15    | Implement deterministic transformation            |
| 16    | Implement external references                     |
| 17    | Establish external operation state machine        |
| 18    | Implement idempotency and receipts                |
| 19    | Implement persistence and concurrency             |
| 20    | Implement ingestion and publication               |
| 21    | Implement exchange coordination                   |
| 22    | Implement external reconciliation                 |
| 23    | Implement protocol and standards bindings         |
| 24    | Implement file exchange, import and export        |
| 25    | Implement historical migration                    |
| 26    | Implement streaming, batching and pagination      |
| 27    | Implement offline exchange                        |
| 28    | Implement reliability and recovery                |
| 29    | Implement distributed execution bindings          |
| 30    | Implement federation                              |
| 31    | Implement resource adaptation                     |
| 32    | Implement connector extensions and SDK            |
| 33    | Implement portability and provider replacement    |
| 34    | Implement simulation and certification            |
| 35    | Reconcile authoritative component integrations    |
| 36    | Complete administration and observability         |
| 37    | Complete conformance and security verification    |
| 38    | Complete compatibility and migration verification |
| 39    | Complete scalability and recovery verification    |
| 40    | Assess D4 readiness                               |

Phases may be subdivided where required, but dependencies and critical correctness requirements shall not be bypassed.

### 100\. D4 readiness requirements

### 0 / 18

Manual D4 design review checklist

0%

Complete repository and applicable governance inspection

Approved responsibility boundaries

Reconciled dependency graph

Complete master design and normative contract

Approved directory and file inventory

Per-file implementation contracts

Verified Security contract integration

Verified GraphQL consumer migration design

Complete authoritative data model

Defined invariants and state machines

Defined transaction and concurrency semantics

Defined monetary preservation requirements

Defined offline and recovery behaviour

Defined protocol and connector contracts

Defined migration and compatibility requirements

Complete test and acceptance matrix

Requirements-to-file traceability

No unresolved architectural ownership conflicts

 Copy review checklist

Completing this manual checklist is not a substitute for independent readiness evidence.

### PART XX — FINAL ARCHITECTURAL ASSESSMENT

### 101\. What Integrations should ultimately achieve

Vimbai Integrations should enable an organisation to connect existing systems, migrate historical information, exchange financial and business documents, consume external observations and communicate with independent installations without surrendering ownership of its financial information.

It should scale from an individual importing a bank statement on an offline mobile device to a multinational organisation coordinating many independent external providers.

It shall remain provider-independent, noncustodial, modular and capable of self-hosted operation.

### 102\. Current versus target capability

| Capability              | Inspected implementation               | Target                        |
| ----------------------- | -------------------------------------- | ----------------------------- |
| GraphQL                 | Legacy sample facade                   | Authoritative execution       |
| Financial mutations     | Non-persistent responses               | Actual authoritative outcomes |
| Currency conversion     | Hardcoded rates                        | Authoritative FX integration  |
| Provider registry       | Absent                                 | Extensible                    |
| Connector registry      | Absent                                 | Extensible                    |
| External schemas        | Limited custom parsing                 | Versioned interoperability    |
| Transformation          | Not implemented as subsystem           | Deterministic                 |
| Historical migration    | Not present in crate                   | Recoverable and incremental   |
| Streaming               | Not supported by existing GraphQL door | Resource-adaptive             |
| External reconciliation | Absent                                 | Durable and evidence-based    |
| Offline integrations    | Not present in crate                   | Supported                     |
| Federation              | Not present in crate                   | Supported                     |
| Connector SDK           | Absent                                 | Documented and verifiable     |
| Security bindings       | Not established in inspected crate     | Zero-trust integration        |
| Documentation           | Minimal source documentation           | Comprehensive                 |
| Readiness               | Not established                        | D4 design target              |

### 103\. Repository verification and remaining blockers

I verified the current Integrations directory, complete manifest, complete crate entry point and the entire 33,623-byte GraphQL source file, including its tests, at commit `b3701b25471cb4cee8268b9b0e3c9dd4d7f27d1f`.

I also inspected the opening governance and repository discovery requirements in `AGENTS.md`.

The following limitations remain:

* The complete gateway, application and runtime consumer graph has not been inspected.

* Applicable architectural decisions, open pull requests, work claims and all neighbouring implementations still require reconciliation.

* The locally developed `SECURITY_CONTRACT.md` was not available at the inspected GitHub commit.

* Proposed provider categories, standards, SDK contracts and expanded modules are architectural requirements, not verified existing implementations.

* The individual documentation files have been specified here but have not been separately authored or committed.

* No repository files were modified, and no compilation or tests were executed.

Consequently, this is a comprehensive proposed master design, not a certified D4 design freeze.

### 104\. Final ownership principle

Ledger Core preserves financial truth.

Accounting interprets financial information.

Security protects operations and information.

Runtime executes workloads.

Events distributes internal changes.

Offline Sync synchronises authoritative records.

Integrations connects Vimbai to the external world without compromising the independence, correctness or authority of any of those components.

The existing `platform/integrations/` crate shall be strengthened and expanded. A separate Integrations V2 is unnecessary.


## TRUST design upgrade: implementation handoff

Preserve existing owners, compatibility obligations and published interfaces. Treat the evidence packet as additional design and test requirements; do not enable behavior from documentation alone.

See [repository adoption and verification](../../../../review/BATCH-118-REPOSITORY-ADOPTION.md). The existing design above is retained verbatim. These additions are proposed requirements, not runtime evidence or blanket supersession.

**Batch 067 implementation handoff reconciliation.** Provider callbacks do not establish Bank credit, debit or receipt allocation; preserve exact deduplication and provenance. See [operation contracts](../../../../review/BATCH-067-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-067-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 058 implementation handoff reconciliation.** Preserve native payment evidence IDs and digest revisions; never generate payout, remittance or notification from a correction. See [operation contracts](../../../../review/BATCH-058-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-058-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 057 implementation handoff reconciliation.** Imported quotes and payment messages retain independent digests, occurrence and recording cuts and source identities; no source event equals FX execution. See [operation contracts](../../../../review/BATCH-057-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-057-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 055 implementation handoff reconciliation.** Preserve immutable scoped case and event revisions; repeated poll and callback are separate transport evidence, not independently spendable principal. See [operation contracts](../../../../review/BATCH-055-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-055-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 054 implementation handoff reconciliation.** Provider and bank adapters preserve stable scoped row/revision IDs, signed components and original bytes. Poll/callback acknowledgment is not financial evidence. See [operation contracts](../../../../review/BATCH-054-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-054-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 053 implementation handoff reconciliation.** Qualify adapter provenance and typed signs; exact external row IDs, content and authorization bind observations. Changing source bytes triggers review, not overwrite. See [operation contracts](../../../../review/BATCH-053-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-053-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 051 implementation handoff reconciliation.** Carrier adapters record source milestones and revisions. Internal provider updates neither confer custody authority nor authorize forwarding protected content. See [operation contracts](../../../../review/BATCH-051-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-051-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 046 implementation handoff reconciliation.** Stage original statement bytes before independent parsing and normalize under a pinned adapter mapping. Connector success is delivery evidence only. See [operation contracts](../../../../review/BATCH-046-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-046-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 044 implementation handoff reconciliation.** The non-custodial pilot records cash observation and never invokes a payment rail. Treat provider import, approval, external disclosure and business effect authority separately. See [operation contracts](../../../../review/BATCH-044-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-044-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 043 compatibility and cutover reconciliation.** During transport or provider migration, bind data types/qualifiers and consent to exact source and destination generations. Do not treat shipped GraphQL representative sample data as authoritative provider facts. Preserve original pending receipt resolvers; never reroute unknown effects to a newly approved destination. [Implementation gates](../../../../review/BATCH-043-IMPLEMENTATION-GATES.md) · [Synthetic verification contracts](../../../../review/BATCH-043-ACCEPTANCE-INDEX.md). The existing text remains intact. No runtime check was run.

**Batch 112 reconciliation.** Treat GraphQL samples as samples and certify provider capabilities and imported observation coverage independently. See [depth review](../../../../review/BATCH-112-IMPORT-CAPTURE-EXPORT-PACKET.md).


# Ownership

This file owns provider-independent connector intake and provenance. The original design below is preserved from the repository.

# Does not own

This file does not own upstream sources, grant issuance, journal durability, or independent settlement.

# Invariants

Revision 65 source observation at 2187ba166dcc (blob fe0677b36a241fe01bf4af9ac9b85179ebb63b16): The pinned master specifies separate ingestion, staging, publication, streaming and connector capabilities.

Proposed qualified behavior: Preserve legacy sample data as unqualified. Authoritative business effects require owning storage receipts and outbound scope needs explicit recipient authorization.

Revision 43 source observation at 2187ba166dcc (blob fe0677b36a241fe01bf4af9ac9b85179ebb63b16): Compiled Integrations exposes GraphQL sample facade; broader connectors are design contracts.

Proposed protected behavior: Require negotiated provider version and independently verified input/output evidence; no synthetic response can authorize a financial event.

Revision 20, source observation at 2187ba166dcc (Git blob fe0677b36a241fe01bf4af9ac9b85179ebb63b16): Preserve the previous capability catalogue; sample GraphQL, legacy feed and protected evidence are distinct.

Proposed protected behavior: Separate transport capture, byte verification, interpretation and authority review. Before committing an adapter cut, account for every row or byte region, bind explicit ownership and parser version, and reconcile all prior results. Compatibility fixtures may remain available but can never satisfy a qualified port.

Preserve existing behavior and public names unless separate migration evidence qualifies a change.

Observed pinned source `rust/crates/platform/integrations/src/graphql.rs:4` (`//! The service is a facade, and it was a facade when it shipped: every query answered fixed sample rows, the arguments`): The shipped GraphQL facade explicitly describes fixed sample rows rather than backed by live records.

Reconciliation rule: Report sample records and qualified owner-backed reads as incompatible evidence classes; labels from the facade may not become authoritative state.

# Integration

```text
scoped owner evidence
   ↓
rust/crates/platform/integrations/INTEGRATIONS-DESIGN.md
   ↓
authorized consumer
```

# Scalability

No semantic limit is imposed on eligible records or exact quantity precision. Bound working sets by explicit per-scope budgets.

# Determinism

Freeze policy and evidence versions; order scoped effects by stable identity.

# Resource safety

Use Safe Rust and native concurrency in the implementation. Do not keep database locks during external lookups.

# Errors

Refusal, stale revision, conflict and unknown outcome have separate meanings.

# Serialization

Encode scoped producer, intent and audience identities, policy/version, digest, generation and independent receipt/outcome class.

Use versioned source/edition IDs, authorized scope and policy cut, explicit completeness and proof type. Encode Money as exact decimals with currency; do not place raw protected data in traces.

Protected representation: Keep an authenticated provider identifier, scoped connection, original envelope digest, canonical evidence digest and versioned cursor independently.

Keep typed scope, exact values and immutable evidence identifiers.

# Testing

File-specific proposed acceptance (NotRun): Fixture sample catalogue count 7 and owner record count unavailable shows sample 7, qualified count unknown, not a confirmed result.

Proposed acceptance IDs ECX03, ECX09, ECX14 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs DX07, DX09, DX10, DX11, DX12 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs IE01, IE04, IE06, IE12, IE13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Keep compatibility tests passing. Proposed cases are NotRun.


---

[Original pinned companion retained verbatim above.]

## Revision 20: import evidence and restart protocol

These are proposed owner contracts. Compatibility adapters may still produce
sample data, partial outcomes, or legacy statuses. No such status is a valid
substitute for a protected receipt.

| Object | Required identity and authority |
|---|---|
| Intake | Integrations binds tenant, Book, registered connection, import operation, exact source size and byte digest, version of encoding and parser profile. Offline capture remains provisional until authorized promotion. |
| Artifact | Documents verifies the original bytes and owns an immutable versioned reference. Its byte receipt says nothing about the statement’s completeness or a receipt’s amount. |
| Item | Banking or another receiving domain owns the observation. Use a verified provider item ID in its account namespace when supplied. Otherwise use the immutable artifact digest and occurrence locator within that artifact; cross-artifact similarity is review evidence, not automatic deduplication. |
| Cut receipt | The domain publishes the complete bounded statement interval, scoped currency, coverage digest, immutable result digest, and continuation checkpoint after all required items reconcile. |
| Finance result | Accounting determines treatment. Ledger Services must independently verify any committed journal. The import operation cannot initiate a transfer or declare settlement. |

1. Check the source binding and current actor before staging. Charge explicit
   byte, item, memory and concurrent-work budgets. Resume only recognized
   offsets under the same immutable source and parser profile. Reject a digest
   conflict rather than trying a different parser silently.
2. Enumerate every source item or unparsed region. Per-item dispositions are
   Staged, Accepted, VerifiedDuplicate, Invalid, Conflict, and Unknown.
   A duplicate requires equal semantic digest at a qualified identity. A
   changed item is preserved as a correction candidate, not a mutation of the
   old accepted bytes. Unknown is resolved at the original owning key.
3. Store restartable chunks privately with version checks. Before publication,
   verify ordered coverage including gaps, scope, currency, direction,
   required metadata, exact arithmetic and independent boundary evidence.
   Use a stable coverage manifest covering item identity, locator and outcome;
   its digest does not replace authoritative item records. A worker restart or
   cancellation cannot promote a partial cut.
4. Atomically make the qualified cut visible and advance the durable checkpoint
   under the expected predecessor. Late or competing submissions have no
   write effect unless independently accepted as another explicit revision.
   Return the original receipt when its commit occurred but the response was
   lost. Authorization at readback is current, not frozen at intake.
5. Notify through a scoped durable intent after qualified visibility. Retain
   transport receipt and consumer acknowledgement separately. Notification or
   parser success does not authorize accounting. Keep the legacy sample and
   existing historical results readable; do not relabel them as qualified.


## Revision 65: scoped integration receipts and repeat-safe consumer effects

Keep compatibility GraphQL behavior labeled as sample data. Legacy mutations can answer without a write, filters may not be applied and unknown exchange conversions can use 1.0. No qualified rate, money movement, business mutation or accounting result may rely on these fields. Paths explicitly marked planned are documentation only. Existing facade may remain while one deliberate transition migrates incompatible flat and directory module paths.

### Interfaces and state evidence

SourceEnvelope carries tenant/Book, original source authority and identity namespace, object/row revision, digest, event time and recorded cut, schema and mapping versions, and exact amount/currency where applicable. ImportIntent seals expected population, plan revision, stable identity, scope and mapping digest. Keep initial capture, staging, validated subset, authorized submission and owner-accepted effect separate. Scope verification, sparse source gaps and parse issues aren't recoverable by assuming zero. In a batch requiring atomic admission, one unresolved record blocks qualified publication. Per-partition progress requires exact scope and coverage; a local total or partial ACK cannot certify a whole cut.

EventPublicationReceipt attests original committed fact or recoverable intent, never every subscriber's state. Outbox entry and event concern a scoped owner operation/digest. Share atomic intent and effect only where one authoritative storage transaction is available. Across stores, expose durable committed source facts and idempotent reconciliation. DeliveryIntent binds event ID, current audience/subscription/delivery generation, exact visible payload digest and authorised provider/target. Attempt ID is a separate child identifier. A transport ACK, verified recipient delivery and independently confirmed business processing are separate typed outcomes. In a duplicate delivery the consumer's own durable guard must prevent double business effects; don't promise arbitrary remote exactly-once.

### Safe commit, scope and recovery

1. Authorize scope before fetching external facts, metadata or documents. Use explicit supported provider/schema and immutable evidence. Process in Safe Rust with budgets for decoded input, record attempts, bytes and CPU, with safe diagnostic redaction; exhaustion cannot masquerade as complete. Do not hold write locks across remote dependency calls.
2. Use durable scoped original operation ID and versioned canonical digest across API retry/restart. Same request yields original qualified owner receipt, conflicting request is refused. A timeout after possible local or remote commit remains Unknown until authorised lookup by original identity. Do not invent a new ID, alternate provider, fresh value or inferred rollback. Worker claim and lease generation must pass expected revision guard before writes or checkpoint advancement; previous worker cannot publish.
3. Before any authorized send recheck current consent, purpose, allowed destination and exact byte/recipient edition. Prepared, queued and submitted aren't delivered. Revocation prevents release and suppresses data in logs or rejected responses. Changing destination or fallback channel cannot inherit prior authorization. Recover exact artifact content and audience rather than treating equal string or hash in another scope as sufficient.
4. Activation after restore requires scoped source identity/cut, full eligible record and effect receipt verification plus explicit writer generation change. Record readback failure, incomplete import or no-effect in safe typed form and leave old authority active where parity is unresolved. Vimbai records evidence only; no holding, transferring or collecting money. The ECX fixtures specify cases but are **NotRun**; baseline tests do not qualify proposed provider/event behaviors.

## Rev169: Integrations file-level implementation readiness

The pinned map contains 833 Rust paths. This overlay adds the remaining 788 colocated contracts and preserves original source and design content. [Acceptance and compatibility](INTEGRATIONS-ACCEPTANCE-169.md) documents the qualified boundary; new acceptance is NotRun. Legacy source and workflows remain unchanged.
