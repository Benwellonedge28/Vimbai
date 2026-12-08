Worked for 21s

### VIMBAI CONTRACTS — COMPREHENSIVE SYSTEM DESIGN

Master design document: `Vimbai/contracts/CONTRACTS-DESIGN.md`

| Attribute                | Specification                                                 |
| ------------------------ | ------------------------------------------------------------- |
| Repository               | Benwellonedge28/Vimbai                                        |
| Component                | contracts/                                                    |
| Architectural layer      | Technical specifications and interoperability                 |
| Target readiness         | D4                                                            |
| Development strategy     | Expansion of existing architecture                            |
| Implementation tooling   | Safe Rust through existing XTASK                              |
| Deployment applicability | Local, offline, self-hosted, cloud, distributed and federated |
| Compatibility            | Versioned, backward-compatible evolution                      |
| Financial integrity      | Delegated to authoritative financial components               |

The objective is to establish a comprehensive, machine-readable, independently verifiable technical contract foundation for Vimbai, supporting everything from an individual using an offline mobile device to multinational organisations operating distributed infrastructure.

The design shall preserve existing functionality, avoid parallel implementations and maintain the authority of `ledger_core`.

### PART I — REPOSITORY INSPECTION

### 1\. Verified repository baseline

I reread the repository directory through the Repository Manager. The current inspected commit remains:

```text
1023c2dd2623e301006aeb3f14c5b3212e76fe55
```

[View the inspected contracts directory on GitHub](https://github.com/Benwellonedge28/Vimbai/tree/1023c2dd2623e301006aeb3f14c5b3212e76fe55/contracts?utm_source=chatgpt.com).

Existing files

### 50

Existing subdirectories

### 5

Generated domain specifications

### 39

Handwritten service specifications

### 6

### 1.1 Existing directory structure

```text
Vimbai/contracts/
├── README.md
├── compatibility/
│   ├── api-compatibility-policy.md
│   ├── deprecation-policy.md
│   ├── event-compatibility-policy.md
│   └── request-conventions.md
└── openapi/
    └── v1/
        ├── domains/
        │   ├── accounting.yaml
        │   ├── admin.yaml
        │   ├── alerts.yaml
        │   ├── analytics.yaml
        │   ├── assets.yaml
        │   ├── audit.yaml
        │   ├── authentication.yaml
        │   ├── automation.yaml
        │   ├── banking.yaml
        │   ├── book-membership.yaml
        │   ├── budgeting.yaml
        │   ├── cache.yaml
        │   ├── calculations.yaml
        │   ├── calculators.yaml
        │   ├── compliance.yaml
        │   ├── costing.yaml
        │   ├── data.yaml
        │   ├── documents.yaml
        │   ├── equity.yaml
        │   ├── events.yaml
        │   ├── finance.yaml
        │   ├── health.yaml
        │   ├── integrations.yaml
        │   ├── invoicing.yaml
        │   ├── ledger.yaml
        │   ├── multimodal.yaml
        │   ├── notifications.yaml
        │   ├── npo.yaml
        │   ├── partnerships.yaml
        │   ├── payables.yaml
        │   ├── payments.yaml
        │   ├── payroll.yaml
        │   ├── platform.yaml
        │   ├── receivables.yaml
        │   ├── reporting.yaml
        │   ├── security.yaml
        │   ├── taxation.yaml
        │   ├── treasury.yaml
        │   └── workflow.yaml
        └── services/
            ├── accounting.yaml
            ├── assets.yaml
            ├── costing.yaml
            ├── equity.yaml
            ├── job-costing.yaml
            └── treasury.yaml
```

### 1.2 Architectural correction

The existing root-level `contracts/` is not a Rust crate. It is a repository-wide technical specification directory.

It should not acquire a separate `Cargo.toml`, runtime engine or independent implementation of Vimbai's financial functionality.

It is also distinct from the financial and commercial contract primitives discussed for `rust/crates/common/contracts/`.

### 1.3 Existing functionality to preserve

The current architecture already provides handwritten OpenAPI contracts, generated route specifications, compatibility policies, request conventions and repository-level verification.

Its existing generation commands are:

```bash
cargo run -p xtask -- openapi
cargo run -p xtask -- openapi --check
```

Its existing coverage tests reside in:

```text
rust/xtask/tests/contracts_cover_every_address.rs
```

Its existing generator resides in:

```text
rust/xtask/src/openapi.rs
```

These shall be expanded rather than replaced with a parallel contract-generation system.

### 2\. Existing weaknesses and expansion requirements

The previous inspection of the README, compatibility policies, generator, coverage tests, monetary specification and selected OpenAPI files at the same pinned commit established the following findings.

| Existing condition                                         | Required improvement                                         |
| ---------------------------------------------------------- | ------------------------------------------------------------ |
| Generated specifications primarily describe route coverage | Complete behavioural contracts                               |
| Six detailed handwritten service contracts                 | Extend verified schema coverage                              |
| Unconstrained generated response schemas                   | Implementation-verified response schemas                     |
| Unnamed path parameter placeholders                        | Valid, named and typed parameters                            |
| Accounting specification approximately 365 KB              | Maintainable modular specifications                          |
| Different authentication representations                   | Consistent security interface definitions                    |
| Error envelope contains an error string                    | Version-compatible structured errors                         |
| HTTP idempotency claims have limited retention             | Separate transport replay from durable financial idempotency |
| Pagination operates over bounded handler results           | Storage-level cursor conformance                             |
| Event policies without dedicated event schema directories  | Versioned event contracts                                    |
| No dedicated shared schema directory                       | Canonical reusable wire schemas                              |
| No dedicated offline protocol specifications               | Offline interoperability contracts                           |
| No dedicated federation specifications                     | Independent installation interoperability                    |
| No dedicated canonical serialization specifications        | Deterministic wire representations                           |
| No dedicated conformance evidence structure                | Traceable implementation verification                        |
| Historical documentation references                        | Documentation reconciliation                                 |
| Fixed minimum inventory thresholds in tests                | Independently derived coverage verification                  |
| No dedicated contract publication structure                | Versioned, reproducible contract releases                    |

These findings must not be interpreted as proof that the corresponding functionality is absent throughout Vimbai. They identify deficiencies and expansion opportunities in the inspected contract layer.

### PART II — PURPOSE AND ARCHITECTURAL AUTHORITY

### 3\. Fundamental purpose

The `contracts/` directory shall become Vimbai's authoritative technical communication specification foundation.

It shall define the observable agreements between:

* Applications and services.

* Services and runtimes.

* Clients and APIs.

* Independent installations.

* Offline devices and synchronisation endpoints.

* Event producers and consumers.

* External integrations.

* Financial systems.

* Database adapter implementations.

* Developer tools and generated SDKs.

Every published interface shall have an identifiable owner, version, lifecycle, schema, behavioural specification, compatibility policy and verification status.

### 4\. Architectural position

### Authoritative implementation components

Ledger Core

Common crates

Domain crates

Platform crates

Runtime

Applications

Database adapters

Infrastructure

### XTASK and conformance verification

Extraction, reconciliation, validation and generation

### Vimbai Contracts

API contracts

Wire schemas

Event contracts

Protocol specifications

Behavioural guarantees

Compatibility policies

Conformance requirements

Versioned specifications

Mobile and desktop

Web applications

Independent installations

External integrations

Developer SDKs

Verification systems

### 5\. Responsibility boundaries

| Component          | Implementation authority               | Contracts responsibility         |
| ------------------ | -------------------------------------- | -------------------------------- |
| ledger_core        | Financial recording and integrity      | Observable guarantees            |
| Ledger Services    | Ledger operations                      | Operation specifications         |
| Accounting         | Accounting recognition and measurement | Accounting interfaces            |
| Common Money       | Exact arithmetic                       | Monetary encoding                |
| Common Currency    | Currency definitions                   | Currency references              |
| Common Contracts   | Financial contract primitives          | Transport schemas                |
| Common Actuarial   | Actuarial calculations                 | Actuarial interfaces             |
| Security           | Security enforcement                   | Security requirements            |
| Identity           | Identity establishment                 | Identity exchange                |
| RBAC and ABAC      | Access decisions                       | Authority context                |
| Runtime            | Execution and scheduling               | Execution interfaces             |
| Events             | Event processing and delivery          | Event schemas                    |
| Synchronisation    | Replication and reconciliation         | Synchronisation protocols        |
| Database adapters  | Persistence                            | Storage conformance requirements |
| Catalog            | Architectural discovery                | Contract references              |
| Monetization       | Entitlement policies                   | Entitlement interfaces           |
| Gateway            | Routing                                | Published route specifications   |
| Developer platform | SDKs and developer tooling             | SDK generation inputs            |
| Infrastructure     | Deployment                             | Deployment-facing interfaces     |
| Legal and Policies | Legal obligations                      | Technical requirement references |
| XTASK              | Generation and validation              | Specification inputs and outputs |

Contracts describe behaviour. Authoritative implementation components execute that behaviour.

### PART III — COMPLETE EXPANDED DIRECTORY STRUCTURE

### 6\. Proposed master structure

The following is the proposed target architecture. Existing directories and specifications shall be preserved and progressively expanded.

```text
Vimbai/contracts/
├── README.md
├── AGENTS.md
├── CONTRACTS-DESIGN.md
├── CONTRACTS-CONTRACT.md
├── CHANGELOG.md
├── RESPONSIBILITY-BOUNDARIES.md
├── AUTHORITY-MATRIX.md
├── CONTRACT-REGISTRY.md
├── COMPATIBILITY.md
├── GOVERNANCE.md
├── SECURITY.md
├── VERIFICATION.md
├── IMPLEMENTATION-STATUS.md
│
├── governance/
├── foundation/
├── registry/
├── ownership/
├── lifecycle/
├── versioning/
├── compatibility/
├── conventions/
├── openapi/
├── schemas/
├── interfaces/
├── protocols/
├── wire/
├── serialization/
├── commands/
├── queries/
├── events/
├── messages/
├── streaming/
├── webhooks/
├── errors/
├── pagination/
├── idempotency/
├── concurrency/
├── consistency/
├── transactions/
├── financial/
├── ledger/
├── accounting/
├── books/
├── organisations/
├── identity/
├── authorisation/
├── security/
├── privacy/
├── cryptography/
├── offline/
├── synchronisation/
├── federation/
├── distributed/
├── resilience/
├── recovery/
├── runtime/
├── storage/
├── interoperability/
├── integrations/
├── extensions/
├── import/
├── export/
├── migration/
├── localisation/
├── observability/
├── performance/
├── resources/
├── discovery/
├── negotiation/
├── consumers/
├── generation/
├── validation/
├── verification/
├── conformance/
├── provenance/
├── integrity/
├── evidence/
├── publication/
├── releases/
├── retirement/
├── archives/
├── tests/
├── fixtures/
├── benchmarks/
├── examples/
└── docs/
```

All new directories shall be introduced when their associated requirements are specified. Empty directories and meaningless placeholder specifications shall not be treated as implementation progress.

### PART IV — GOVERNANCE AND FOUNDATION

### 7\. Governance

```text
governance/
├── README.md
├── GOVERNANCE-DESIGN.md
├── GOVERNANCE-CONTRACT.md
├── principles.md
├── authority.md
├── responsibilities.md
├── approvals.md
├── exceptions.md
├── escalation.md
├── change-control/
│   ├── proposals.md
│   ├── impact-assessment.md
│   ├── review.md
│   ├── approval.md
│   └── implementation.md
├── stewardship/
│   ├── contract-owners.md
│   ├── implementation-owners.md
│   ├── consumer-representatives.md
│   └── verification-owners.md
└── decisions/
    ├── README.md
    └── decision-record.schema.json
```

Every contract change shall identify its responsible owner, affected consumers, security implications, financial implications and compatibility classification.

Repository-wide architectural decisions remain in their existing authoritative location. This directory references them rather than creating competing ADRs.

### 8\. Foundation

```text
foundation/
├── README.md
├── principles.md
├── terminology.md
├── invariants.md
├── scope.md
├── authority.md
├── identifiers/
│   ├── contract-id.schema.json
│   ├── operation-id.schema.json
│   ├── schema-id.schema.json
│   └── namespace-rules.md
├── metadata/
│   ├── contract-metadata.schema.json
│   ├── implementation-reference.schema.json
│   ├── evidence-reference.schema.json
│   └── compatibility-reference.schema.json
└── semantics/
    ├── normative-language.md
    ├── observable-behaviour.md
    ├── preconditions.md
    ├── postconditions.md
    ├── invariants.md
    └── side-effects.md
```

The foundation establishes a consistent language for all technical specifications.

### 9\. Registry and ownership

```text
registry/
├── README.md
├── registry.schema.json
├── contract-index.json
├── indexes/
│   ├── by-namespace.json
│   ├── by-version.json
│   ├── by-owner.json
│   ├── by-interface.json
│   └── by-lifecycle.json
└── validation/
    ├── uniqueness.md
    ├── reference-integrity.md
    └── completeness.md

ownership/
├── README.md
├── ownership.schema.json
├── ownership-rules.md
├── delegation.md
├── shared-contracts.md
└── reconciliation/
    ├── catalog-references.md
    ├── implementation-references.md
    └── unresolved-ownership.md
```

The contract registry shall index technical specification identities.

The existing `catalog/` remains authoritative for architectural service and capability ownership. Contract ownership records shall reference those identities where applicable.

No second manually maintained service catalogue shall be created.

### PART V — CONTRACT LIFECYCLE AND VERSIONING

### 10\. Lifecycle

```text
lifecycle/
├── README.md
├── lifecycle.schema.json
├── transitions.md
├── requirements/
│   ├── proposed.md
│   ├── draft.md
│   ├── reviewed.md
│   ├── approved.md
│   ├── implemented.md
│   ├── verified.md
│   ├── published.md
│   ├── deprecated.md
│   └── retired.md
└── controls/
    ├── promotion.md
    ├── suspension.md
    ├── withdrawal.md
    └── reinstatement.md
```

A contract being approved shall not automatically mean it is implemented. An implemented contract shall not automatically mean it has passed conformance verification.

### 11\. Versioning

```text
versioning/
├── README.md
├── versioning-policy.md
├── version.schema.json
├── api/
│   ├── major-versions.md
│   ├── compatible-revisions.md
│   └── coexistence.md
├── schemas/
│   ├── evolution.md
│   └── resolution.md
├── protocols/
│   ├── negotiation.md
│   └── supported-ranges.md
├── events/
│   ├── event-versions.md
│   └── consumer-evolution.md
└── compatibility-matrices/
    ├── matrix.schema.json
    └── generation.md
```

API versions, event versions, schema versions, protocol versions, database versions and application releases shall remain distinct.

An application upgrade must not unnecessarily force every independent installation to upgrade simultaneously.

### PART VI — EXISTING COMPATIBILITY EXPANSION

### 12\. Compatibility directory

```text
compatibility/
├── README.md
├── COMPATIBILITY-DESIGN.md
├── api-compatibility-policy.md
├── event-compatibility-policy.md
├── deprecation-policy.md
├── request-conventions.md
├── schema-compatibility-policy.md
├── protocol-compatibility-policy.md
├── financial-compatibility-policy.md
├── security-compatibility-policy.md
├── offline-compatibility-policy.md
├── behavioural/
│   ├── semantic-changes.md
│   ├── defaults.md
│   ├── ordering.md
│   ├── side-effects.md
│   └── error-semantics.md
├── structural/
│   ├── fields.md
│   ├── types.md
│   ├── enumerations.md
│   ├── nullability.md
│   └── required-properties.md
├── consumers/
│   ├── forward-compatibility.md
│   ├── backward-compatibility.md
│   ├── mixed-version-operation.md
│   └── unsupported-versions.md
└── verification/
    ├── breaking-change-detection.md
    ├── semantic-review.md
    └── compatibility-evidence.md
```

The four existing files shall remain at their current paths.

Compatibility verification must detect financial meaning changes even when the JSON structure remains unchanged.

For example, changing a calculation from annual to monthly interest without changing its response schema is still a semantic breaking change.

### 13\. Communication conventions

```text
conventions/
├── README.md
├── naming.md
├── operation-identifiers.md
├── resource-identifiers.md
├── headers.md
├── content-types.md
├── timestamps.md
├── decimal-values.md
├── null-and-absence.md
├── enumerations.md
├── binary-data.md
├── request/
│   ├── validation.md
│   ├── defaults.md
│   └── scope.md
└── response/
    ├── metadata.md
    ├── status.md
    ├── warnings.md
    └── partial-results.md
```

The existing `compatibility/request-conventions.md` shall remain the normative entry point until any redistribution of its requirements is reconciled.

### PART VII — OPENAPI ARCHITECTURE

### 14\. Existing OpenAPI expansion

```text
openapi/
├── README.md
├── OPENAPI-DESIGN.md
├── OPENAPI-CONTRACT.md
├── generation-policy.md
├── specification-policy.md
├── v1/
│   ├── README.md
│   ├── domains/
│   │   └── [all 39 existing YAML specifications]
│   ├── services/
│   │   ├── accounting.yaml
│   │   ├── assets.yaml
│   │   ├── costing.yaml
│   │   ├── equity.yaml
│   │   ├── job-costing.yaml
│   │   └── treasury.yaml
│   ├── components/
│   │   ├── parameters/
│   │   │   ├── book-id.yaml
│   │   │   ├── resource-id.yaml
│   │   │   ├── idempotency-key.yaml
│   │   │   ├── cursor.yaml
│   │   │   └── limit.yaml
│   │   ├── headers/
│   │   │   ├── correlation-id.yaml
│   │   │   ├── retry-after.yaml
│   │   │   └── version.yaml
│   │   ├── responses/
│   │   │   ├── errors.yaml
│   │   │   ├── accepted.yaml
│   │   │   ├── conflict.yaml
│   │   │   └── unavailable.yaml
│   │   ├── security/
│   │   │   ├── bearer-auth.yaml
│   │   │   └── scope-requirements.yaml
│   │   └── schemas/
│   │       └── references.yaml
│   ├── operations/
│   │   ├── financial/
│   │   ├── organisational/
│   │   ├── administrative/
│   │   └── platform/
│   └── bundles/
│       ├── README.md
│       └── bundle-manifest.schema.json
├── overlays/
│   ├── public/
│   ├── internal/
│   ├── local/
│   └── restricted/
└── validation/
    ├── specification-rules.md
    ├── route-coverage.md
    ├── operation-uniqueness.md
    ├── parameter-validation.md
    └── reference-resolution.md
```

`v2/` shall only be introduced when an approved incompatible interface change requires it. It must not become a parallel replacement architecture without necessity.

### 14.1 Specification composition

Large domain specifications shall progressively become modular.

The existing generated YAML files may remain as compatibility bundles while their source components become more maintainable.

There must be exactly one authoritative specification for each operation. Generated bundles may reproduce that specification but shall not become separately editable sources.

### 14.2 Operation completeness

Every production-certified operation shall specify its:

| Requirement    | Description                                 |
| -------------- | ------------------------------------------- |
| Identity       | Stable operation identifier                 |
| Ownership      | Authoritative implementation owner          |
| Method         | Supported operation method                  |
| Address        | Valid interface address                     |
| Input          | Request schema and constraints              |
| Output         | Response schema                             |
| Authentication | Required identity mechanism                 |
| Authorisation  | Required access context                     |
| Scope          | Book, organisation or installation boundary |
| Preconditions  | Conditions before execution                 |
| Postconditions | Guaranteed successful result                |
| Side effects   | Observable changes                          |
| Errors         | Expected failure conditions                 |
| Idempotency    | Replay and duplication behaviour            |
| Concurrency    | Conflict and ordering behaviour             |
| Consistency    | Visibility and freshness guarantees         |
| Version        | Supported contract version                  |
| Evidence       | Implementation verification references      |

Generated route-only specifications shall remain explicitly distinguishable from complete behavioural specifications.

### PART VIII — CANONICAL SCHEMAS

### 15\. Shared schema architecture

```text
schemas/
├── README.md
├── SCHEMAS-DESIGN.md
├── schema-policy.md
├── primitives/
│   ├── identifier.schema.json
│   ├── decimal.schema.json
│   ├── integer.schema.json
│   ├── timestamp.schema.json
│   ├── date.schema.json
│   ├── duration.schema.json
│   ├── binary.schema.json
│   └── language-tag.schema.json
├── financial/
│   ├── money.schema.json
│   ├── currency-reference.schema.json
│   ├── exchange-rate.schema.json
│   ├── quantity.schema.json
│   ├── unit-reference.schema.json
│   ├── percentage.schema.json
│   ├── ratio.schema.json
│   ├── valuation-reference.schema.json
│   └── instrument-reference.schema.json
├── identity/
│   ├── subject-reference.schema.json
│   ├── device-reference.schema.json
│   ├── organisation-reference.schema.json
│   └── book-reference.schema.json
├── context/
│   ├── request-context.schema.json
│   ├── execution-context.schema.json
│   ├── authority-context.schema.json
│   └── jurisdiction-reference.schema.json
├── metadata/
│   ├── revision.schema.json
│   ├── provenance.schema.json
│   ├── correlation.schema.json
│   └── classification-reference.schema.json
├── collections/
│   ├── page.schema.json
│   ├── cursor.schema.json
│   └── collection-metadata.schema.json
├── errors/
│   ├── legacy-error.schema.json
│   └── structured-error.schema.json
└── references/
    ├── external-schema.schema.json
    └── implementation-type.schema.json
```

These schemas describe representations of existing authoritative types. They do not implement those types.

The Money schema, for example, must be reconciled with `vimbai_common::Money` rather than establishing an independent monetary representation.

### PART IX — INTERFACES AND PROTOCOLS

### 16\. Interface contracts

```text
interfaces/
├── README.md
├── interface.schema.json
├── http/
│   ├── request.md
│   ├── response.md
│   └── status-semantics.md
├── local/
│   ├── invocation.md
│   ├── result.md
│   └── cancellation.md
├── cli/
│   ├── arguments.md
│   ├── exit-status.md
│   └── machine-readable-output.md
├── ipc/
│   ├── framing.md
│   ├── session.md
│   └── peer-identity.md
├── ffi/
│   ├── abi-versioning.md
│   ├── ownership.md
│   └── error-boundaries.md
└── adapters/
    ├── capabilities.md
    ├── invocation.md
    └── failure-semantics.md
```

Local, IPC and FFI specifications shall only be promoted to implemented status after the actual interfaces have been inspected and verified.

The contracts directory shall not introduce unsafe Rust or implement foreign-function bindings.

### 17\. Protocol architecture

```text
protocols/
├── README.md
├── PROTOCOLS-DESIGN.md
├── protocol.schema.json
├── foundation/
│   ├── framing.md
│   ├── envelopes.md
│   ├── message-identification.md
│   └── correlation.md
├── sessions/
│   ├── establishment.md
│   ├── negotiation.md
│   ├── renewal.md
│   ├── termination.md
│   └── recovery.md
├── transport/
│   ├── reliability.md
│   ├── ordering.md
│   ├── retransmission.md
│   └── flow-control.md
└── state-machines/
    ├── connection.md
    ├── request.md
    ├── stream.md
    └── session.md
```

The directory shall specify supported protocol semantics without implementing network transports or introducing unnecessary protocol dependencies.

### PART X — WIRE AND SERIALIZATION

### 18\. Wire representation

```text
wire/
├── README.md
├── WIRE-CONTRACT.md
├── envelopes/
│   ├── request.schema.json
│   ├── response.schema.json
│   ├── event.schema.json
│   └── metadata.schema.json
├── formats/
│   ├── json.md
│   ├── binary.md
│   ├── base64.md
│   └── content-negotiation.md
├── financial/
│   ├── money.md
│   ├── exact-decimals.md
│   ├── currencies.md
│   ├── rates.md
│   └── rounding-boundaries.md
└── validation/
    ├── malformed-input.md
    ├── unknown-fields.md
    ├── unsupported-formats.md
    └── precision-loss.md
```

### 19\. Canonical serialization

```text
serialization/
├── README.md
├── SERIALIZATION-CONTRACT.md
├── canonical/
│   ├── object-ordering.md
│   ├── string-encoding.md
│   ├── unicode.md
│   ├── decimal-encoding.md
│   ├── timestamp-encoding.md
│   ├── nullability.md
│   └── binary-encoding.md
├── deterministic/
│   ├── canonical-bytes.md
│   ├── hashing-inputs.md
│   ├── signature-inputs.md
│   └── cross-platform-equivalence.md
├── compatibility/
│   ├── legacy-encodings.md
│   ├── versioned-encodings.md
│   └── unknown-fields.md
└── verification/
    ├── round-trip.md
    ├── canonical-equivalence.md
    └── golden-vectors.md
```

Canonical serialization must guarantee that equivalent inputs produce the prescribed canonical representation across supported implementations.

Ledger-specific hash-chain serialization remains under the authority of `ledger_core`. These specifications shall reference its established format and must never silently change existing ledger hashes.

### PART XI — COMMANDS, QUERIES AND MESSAGES

### 20\. Command contracts

```text
commands/
├── README.md
├── command-envelope.schema.json
├── command-result.schema.json
├── command-semantics.md
├── lifecycle/
│   ├── accepted.md
│   ├── rejected.md
│   ├── executing.md
│   ├── completed.md
│   └── cancelled.md
├── execution/
│   ├── synchronous.md
│   ├── asynchronous.md
│   ├── deferred.md
│   └── batch.md
└── guarantees/
    ├── authority.md
    ├── idempotency.md
    ├── atomicity.md
    └── completion.md
```

Command acceptance must not be confused with successful execution or durable financial commitment.

### 21\. Query contracts

```text
queries/
├── README.md
├── query-envelope.schema.json
├── query-result.schema.json
├── filtering/
│   ├── expressions.md
│   ├── comparison.md
│   └── validation.md
├── sorting/
│   ├── ordering.md
│   └── stable-tiebreakers.md
├── temporal/
│   ├── as-of.md
│   ├── effective-time.md
│   ├── recorded-time.md
│   └── snapshot-reference.md
└── guarantees/
    ├── consistency.md
    ├── completeness.md
    ├── freshness.md
    └── access-scope.md
```

Financial queries shall identify the snapshot, effective date or revision against which their results were produced where relevant.

### 22\. Messages

```text
messages/
├── README.md
├── message-envelope.schema.json
├── message-identity.md
├── correlation.md
├── causation.md
├── delivery/
│   ├── acknowledgement.md
│   ├── duplicate-delivery.md
│   ├── expiration.md
│   └── rejection.md
└── compatibility/
    ├── producer.md
    ├── consumer.md
    └── unknown-message-types.md
```

Message delivery guarantees must be verified against the actual transport and persistence mechanisms.

### PART XII — EVENT-DRIVEN INTEROPERABILITY

### 23\. Event contracts

```text
events/
├── README.md
├── EVENTS-DESIGN.md
├── EVENTS-CONTRACT.md
├── envelope/
│   ├── event.schema.json
│   ├── metadata.schema.json
│   └── scope.schema.json
├── registry/
│   ├── event-index.json
│   └── event-registration.schema.json
├── v1/
│   ├── financial/
│   │   ├── ledger/
│   │   ├── accounting/
│   │   ├── assets/
│   │   ├── liabilities/
│   │   └── treasury/
│   ├── organisational/
│   │   ├── books/
│   │   ├── membership/
│   │   └── organisations/
│   ├── operational/
│   │   ├── workflow/
│   │   ├── automation/
│   │   └── documents/
│   └── platform/
│       ├── security/
│       ├── identity/
│       ├── synchronisation/
│       └── runtime/
├── delivery/
│   ├── delivery-semantics.md
│   ├── ordering.md
│   ├── acknowledgements.md
│   ├── replay.md
│   ├── duplicates.md
│   └── recovery.md
└── compatibility/
    ├── evolution.md
    ├── consumer-tolerance.md
    └── retired-events.md
```

The event categories are proposed extension points. Concrete event schemas shall only be registered after their producers, consumers and observable semantics are established.

The event layer must distinguish committed financial events from provisional notifications.

### 24\. Streaming

```text
streaming/
├── README.md
├── STREAMING-CONTRACT.md
├── session/
│   ├── establishment.md
│   ├── subscription.md
│   ├── cancellation.md
│   └── termination.md
├── frames/
│   ├── data.schema.json
│   ├── control.schema.json
│   ├── acknowledgement.schema.json
│   └── error.schema.json
├── reliability/
│   ├── sequence.md
│   ├── resume.md
│   ├── checkpoints.md
│   └── interrupted-streams.md
└── resources/
    ├── backpressure.md
    ├── negotiated-windows.md
    └── flow-control.md
```

Streaming shall support incremental processing without requiring complete datasets to reside in memory.

### 25\. Webhooks

```text
webhooks/
├── README.md
├── subscription.schema.json
├── delivery.schema.json
├── acknowledgement.schema.json
├── authentication.md
├── signature-verification.md
├── retry-semantics.md
├── duplicate-delivery.md
├── expiration.md
└── endpoint-lifecycle.md
```

Webhook signatures, key management and delivery execution remain the responsibilities of the corresponding platform and security implementations.

### PART XIII — CORRECTNESS AND EXECUTION GUARANTEES

### 26\. Errors

```text
errors/
├── README.md
├── ERRORS-CONTRACT.md
├── registry/
│   ├── error-code.schema.json
│   └── error-index.json
├── categories/
│   ├── validation.md
│   ├── authentication.md
│   ├── authorisation.md
│   ├── conflict.md
│   ├── financial-integrity.md
│   ├── unavailable.md
│   ├── resource-exhaustion.md
│   └── unsupported-version.md
├── semantics/
│   ├── retryable.md
│   ├── permanent.md
│   ├── indeterminate.md
│   ├── partial-failure.md
│   └── safe-disclosure.md
└── compatibility/
    ├── legacy-envelope.md
    └── structured-envelope.md
```

The existing error envelope must be preserved for existing consumers.

A proposed compatible extension, subject to consumer verification, could be:

```json
{
  "error": "The request conflicts with an existing operation.",
  "code": "operation.conflict",
  "retryable": false,
  "correlation_id": "example-correlation-id"
}
```

Error codes shall be stable and machine-readable. Human-readable messages shall not become the basis of financial application logic.

### 27\. Pagination

```text
pagination/
├── README.md
├── PAGINATION-CONTRACT.md
├── cursor/
│   ├── encoding.md
│   ├── scope.md
│   ├── expiration.md
│   ├── integrity.md
│   └── resumption.md
├── ordering/
│   ├── stable-order.md
│   └── deterministic-tiebreakers.md
├── consistency/
│   ├── snapshot-pagination.md
│   ├── live-pagination.md
│   └── concurrent-modifications.md
└── verification/
    ├── completeness.md
    ├── duplicate-prevention.md
    └── large-collections.md
```

The target shall permit complete traversal of arbitrarily large collections subject to available resources, permissions and explicitly documented retention policies.

A fixed handler ceiling must not silently truncate the logical collection.

### 28\. Idempotency

```text
idempotency/
├── README.md
├── IDEMPOTENCY-CONTRACT.md
├── transport/
│   ├── request-keys.md
│   ├── request-fingerprints.md
│   ├── response-replay.md
│   └── retention.md
├── operations/
│   ├── operation-identity.md
│   ├── duplicate-detection.md
│   ├── conflicting-reuse.md
│   └── indeterminate-results.md
├── financial/
│   ├── durable-operation-reference.md
│   ├── duplicate-posting-prevention.md
│   └── ledger-authority.md
└── recovery/
    ├── interrupted-requests.md
    ├── restart.md
    └── offline-replay.md
```

Transport idempotency and financial idempotency are different guarantees.

A network timeout followed by a retry must not produce duplicate financial postings.

The implementation of that financial guarantee belongs to the ledger and authoritative orchestration components.

### 29\. Concurrency

```text
concurrency/
├── README.md
├── CONCURRENCY-CONTRACT.md
├── revisions/
│   ├── expected-revision.md
│   ├── stale-revision.md
│   └── revision-conflict.md
├── operations/
│   ├── concurrent-reads.md
│   ├── concurrent-writes.md
│   ├── competing-commands.md
│   └── cancellation-races.md
├── ordering/
│   ├── causal-order.md
│   ├── per-resource-order.md
│   └── ordering-boundaries.md
└── guarantees/
    ├── lost-update-prevention.md
    ├── isolation.md
    └── conflict-reporting.md
```

The contracts shall specify observable concurrency behaviour without implementing locks, schedulers or database isolation mechanisms.

### 30\. Consistency

```text
consistency/
├── README.md
├── CONSISTENCY-CONTRACT.md
├── models/
│   ├── strong-consistency.md
│   ├── causal-consistency.md
│   ├── eventual-consistency.md
│   └── snapshot-consistency.md
├── visibility/
│   ├── read-after-write.md
│   ├── committed-state.md
│   ├── provisional-state.md
│   └── stale-projections.md
└── verification/
    ├── consistency-claims.md
    └── cross-interface-equivalence.md
```

Each operation must declare the consistency model it actually guarantees. Eventual consistency shall not be presented as authoritative financial commitment.

### 31\. Transactions

```text
transactions/
├── README.md
├── TRANSACTIONS-CONTRACT.md
├── lifecycle/
│   ├── proposed.md
│   ├── validated.md
│   ├── committed.md
│   ├── rejected.md
│   └── indeterminate.md
├── guarantees/
│   ├── atomicity.md
│   ├── isolation.md
│   ├── durability.md
│   ├── consistency.md
│   └── visibility.md
├── coordination/
│   ├── transaction-boundaries.md
│   ├── batch-semantics.md
│   ├── compensation.md
│   └── partial-failure.md
└── recovery/
    ├── commit-confirmation.md
    ├── interrupted-commit.md
    └── outcome-resolution.md
```

Compensation shall not mean deleting or rewriting committed ledger history.

### PART XIV — FINANCIAL INTERFACE CONTRACTS

### 32\. Financial contracts

```text
financial/
├── README.md
├── FINANCIAL-CONTRACT.md
├── money/
│   ├── representation.md
│   ├── precision.md
│   ├── rounding.md
│   ├── allocation.md
│   └── reconciliation.md
├── currencies/
│   ├── currency-identification.md
│   ├── exchange-rate-references.md
│   └── conversion-results.md
├── instruments/
│   ├── instrument-references.md
│   ├── valuation-results.md
│   └── measurement-context.md
├── calculations/
│   ├── calculation-request.md
│   ├── calculation-result.md
│   ├── assumptions.md
│   ├── methodology-reference.md
│   └── reproducibility.md
├── actuarial/
│   ├── model-reference.md
│   ├── assumption-set.md
│   ├── scenario-request.md
│   ├── projection-result.md
│   └── uncertainty.md
└── standards/
    ├── accounting-standard-reference.md
    ├── jurisdiction-reference.md
    └── effective-version.md
```

### 32.1 Monetary representation

The existing `rust/MONEY.md` and database wire adapter establish the current monetary boundary.

The target contracts shall preserve:

| Requirement                     | Specification                       |
| ------------------------------- | ----------------------------------- |
| Internal monetary authority     | vimbai_common::Money                |
| Monetary transport              | Exact decimal strings               |
| Existing publication convention | Six decimal places                  |
| Arithmetic                      | Exact monetary arithmetic           |
| Floating-point money            | Prohibited                          |
| Rounding                        | Explicit boundary and policy        |
| Currency identity               | Authoritative currency reference    |
| Higher precision                | Explicitly specified where required |

Six decimal places at an existing interface boundary must not become an arbitrary internal precision ceiling.

Financial instruments, actuarial assumptions and exchange rates may require greater precision. Such extensions must be reconciled with existing wire compatibility.

### 33\. Ledger contracts

```text
ledger/
├── README.md
├── LEDGER-INTERFACE-CONTRACT.md
├── authority/
│   ├── ledger-core-reference.md
│   ├── posting-authority.md
│   └── financial-truth.md
├── posting/
│   ├── request-reference.md
│   ├── result-reference.md
│   ├── rejection.md
│   └── commit-receipt.md
├── guarantees/
│   ├── atomicity.md
│   ├── consistency.md
│   ├── isolation.md
│   ├── durability.md
│   ├── immutability.md
│   ├── determinism.md
│   ├── idempotency.md
│   ├── traceability.md
│   └── recoverability.md
├── verification/
│   ├── integrity-evidence.md
│   ├── independent-verification.md
│   ├── reconciliation-result.md
│   └── verification-failure.md
└── history/
    ├── historical-queries.md
    ├── reversal-references.md
    └── audit-references.md
```

This directory shall not contain a second ledger specification that contradicts `ledger_core`.

Its role is to expose externally observable guarantees and reference authoritative ledger definitions.

### 34\. Accounting contracts

```text
accounting/
├── README.md
├── ACCOUNTING-INTERFACE-CONTRACT.md
├── processing/
│   ├── transaction-processing.md
│   ├── recognition-result.md
│   └── processing-status.md
├── statements/
│   ├── statement-request.md
│   ├── statement-result.md
│   ├── balance-sheet.md
│   ├── income-statement.md
│   ├── cash-flow.md
│   └── changes-in-equity.md
├── temporal/
│   ├── real-time-reporting.md
│   ├── historical-reporting.md
│   ├── effective-period.md
│   └── comparative-period.md
└── guarantees/
    ├── reconciliation.md
    ├── source-revision.md
    ├── completeness.md
    └── provisional-results.md
```

Vimbai users shall be able to request financial statements for any supported reporting time without being forced to wait for a month-end or year-end closing operation.

The interface must distinguish a complete committed statement from a projection that is still processing.

The accounting domain remains responsible for accounting principles and calculations.

### PART XV — BOOKS AND ORGANISATIONS

### 35\. Book contracts

```text
books/
├── README.md
├── BOOKS-INTERFACE-CONTRACT.md
├── identity/
│   ├── book-reference.md
│   ├── book-type-reference.md
│   └── book-revision.md
├── scope/
│   ├── book-isolation.md
│   ├── membership-context.md
│   └── resource-ownership.md
├── applicability/
│   ├── applicability.schema.json
│   ├── capability-reference.md
│   └── entitlement-reference.md
├── lifecycle/
│   ├── creation.md
│   ├── activation.md
│   ├── suspension.md
│   └── archival.md
└── extensions/
    ├── book-registration.schema.json
    ├── interface-applicability.md
    └── conformance.md
```

The architecture shall support Personal, Household, Community, Sole Trader and Company Books, as well as future Book types.

Adding another Book shall require only its authoritative registration, applicability mappings, relevant contract extensions and verification.

It shall not require rewriting every existing API specification.

### 36\. Organisation contracts

```text
organisations/
├── README.md
├── organisation-reference.schema.json
├── scope/
│   ├── organisational-boundaries.md
│   ├── book-relationships.md
│   └── delegated-authority.md
├── hierarchy/
│   ├── parent-reference.md
│   ├── subsidiary-reference.md
│   └── reporting-scope.md
└── isolation/
    ├── data-isolation.md
    ├── failure-isolation.md
    └── resource-isolation.md
```

One organisation's failure must not automatically compromise the financial records or availability of unrelated organisations.

### PART XVI — END-TO-END SECURITY

### 37\. Identity

```text
identity/
├── README.md
├── IDENTITY-INTERFACE-CONTRACT.md
├── subjects/
│   ├── user-reference.md
│   ├── service-reference.md
│   └── device-reference.md
├── authentication/
│   ├── credentials.md
│   ├── token-context.md
│   ├── session-context.md
│   └── authentication-result.md
└── evidence/
    ├── identity-evidence.md
    ├── issuer-reference.md
    ├── freshness.md
    └── revocation.md
```

Client-supplied identity headers shall not constitute proof of identity.

The existing gateway-derived identity convention shall be preserved and strengthened through end-to-end verification.

### 38\. Authorisation

```text
authorisation/
├── README.md
├── AUTHORISATION-CONTRACT.md
├── context/
│   ├── subject.md
│   ├── resource.md
│   ├── action.md
│   ├── environment.md
│   └── scope.md
├── decisions/
│   ├── permit.md
│   ├── deny.md
│   ├── approval-required.md
│   ├── step-up-required.md
│   ├── indeterminate.md
│   └── not-applicable.md
└── evidence/
    ├── decision-reference.md
    ├── policy-version.md
    ├── obligations.md
    └── decision-expiration.md
```

The proposed decision representations must be reconciled with the authoritative security, RBAC and ABAC implementations.

### 39\. Security

```text
security/
├── README.md
├── SECURITY-INTERFACE-CONTRACT.md
├── trust/
│   ├── trust-boundaries.md
│   ├── zero-trust.md
│   └── service-identity.md
├── transport/
│   ├── confidentiality.md
│   ├── integrity.md
│   └── peer-authentication.md
├── requests/
│   ├── replay-protection.md
│   ├── tamper-detection.md
│   ├── scope-validation.md
│   └── input-validation.md
├── responses/
│   ├── safe-errors.md
│   ├── sensitive-fields.md
│   └── disclosure-controls.md
└── verification/
    ├── negative-security-tests.md
    ├── cross-book-isolation.md
    └── authority-spoofing.md
```

### 40\. Privacy

```text
privacy/
├── README.md
├── data-minimisation.md
├── purpose-reference.md
├── classification-reference.md
├── disclosure.md
├── redaction.md
├── retention-reference.md
├── cross-boundary-transfer.md
└── verification/
    ├── unnecessary-disclosure.md
    └── sensitive-data-leakage.md
```

Privacy contracts shall reference authoritative policies rather than independently defining legal retention periods or privacy obligations.

### 41\. Cryptography

```text
cryptography/
├── README.md
├── CRYPTOGRAPHIC-INTERFACE-CONTRACT.md
├── algorithms/
│   ├── algorithm-identifiers.md
│   ├── supported-profiles.md
│   └── algorithm-agility.md
├── signatures/
│   ├── signature-envelope.schema.json
│   ├── signed-content.md
│   └── verification-result.md
├── encryption/
│   ├── encrypted-envelope.schema.json
│   └── encryption-metadata.md
└── keys/
    ├── key-reference.md
    ├── rotation-reference.md
    └── revocation-reference.md
```

No cryptographic algorithms, key stores or secret material shall be implemented or stored in this directory.

### PART XVII — OFFLINE-FIRST AND DISTRIBUTED INTEROPERABILITY

### 42\. Offline contracts

```text
offline/
├── README.md
├── OFFLINE-CONTRACT.md
├── capabilities/
│   ├── locally-available.md
│   ├── connectivity-required.md
│   └── deferred-capabilities.md
├── execution/
│   ├── local-invocation.md
│   ├── deferred-operations.md
│   ├── local-results.md
│   └── pending-confirmation.md
├── authority/
│   ├── offline-authority.md
│   ├── authority-expiration.md
│   └── revocation-reconciliation.md
└── recovery/
    ├── reconnect.md
    ├── interrupted-operations.md
    └── reconciliation.md
```

The contract shall distinguish locally committed financial operations from operations requiring confirmation by another authoritative installation.

Offline operation shall not imply unrestricted access or unrestricted replication.

### 43\. Synchronisation

```text
synchronisation/
├── README.md
├── SYNCHRONISATION-CONTRACT.md
├── negotiation/
│   ├── capabilities.md
│   ├── protocol-version.md
│   └── replica-identity.md
├── exchange/
│   ├── manifest.schema.json
│   ├── change-set.schema.json
│   ├── checkpoint.schema.json
│   └── acknowledgement.schema.json
├── consistency/
│   ├── revision-tracking.md
│   ├── causal-dependencies.md
│   └── conflict-reporting.md
├── recovery/
│   ├── interrupted-transfer.md
│   ├── resume.md
│   └── missing-dependencies.md
└── verification/
    ├── convergence.md
    ├── duplicate-exchange.md
    └── financial-integrity.md
```

The synchronisation implementation remains authoritative for conflict detection and reconciliation.

A generic last-write-wins strategy must never override committed ledger history.

### 44\. Federation

```text
federation/
├── README.md
├── FEDERATION-CONTRACT.md
├── peers/
│   ├── installation-identity.md
│   ├── peer-discovery.md
│   ├── capability-exchange.md
│   └── peer-lifecycle.md
├── trust/
│   ├── trust-establishment.md
│   ├── trust-revocation.md
│   └── delegated-authority.md
├── exchange/
│   ├── federation-envelope.schema.json
│   ├── permitted-data.md
│   ├── request-routing.md
│   └── response-validation.md
└── compatibility/
    ├── independent-versions.md
    ├── protocol-negotiation.md
    └── incompatible-peers.md
```

Independent Vimbai installations shall not be required to depend on one central installation for ordinary local financial operations.

### 45\. Distributed operation

```text
distributed/
├── README.md
├── DISTRIBUTED-CONTRACT.md
├── topology/
│   ├── node-reference.md
│   ├── installation-reference.md
│   └── partition-reference.md
├── coordination/
│   ├── operation-ownership.md
│   ├── authority-transfer.md
│   └── fencing-reference.md
├── failures/
│   ├── network-partition.md
│   ├── unavailable-peer.md
│   ├── duplicate-delivery.md
│   └── uncertain-outcome.md
└── guarantees/
    ├── consistency-boundaries.md
    ├── isolation-boundaries.md
    └── recovery-boundaries.md
```

Distributed contracts shall not claim that all operations can simultaneously provide unrestricted availability and strong consistency during network partitions.

Each operation must declare its actual failure and consistency behaviour.

### PART XVIII — RESILIENCE AND RECOVERY

### 46\. Resilience

```text
resilience/
├── README.md
├── RESILIENCE-CONTRACT.md
├── timeouts.md
├── cancellation.md
├── retries.md
├── backpressure.md
├── overload.md
├── degraded-operation.md
├── dependency-unavailability.md
├── failure-isolation.md
└── recovery-semantics.md
```

Retries shall be governed by operation semantics. A retryable transport failure must not be interpreted as permission to execute a non-idempotent financial operation again.

### 47\. Recovery

```text
recovery/
├── README.md
├── RECOVERY-CONTRACT.md
├── checkpoints/
│   ├── checkpoint-reference.md
│   └── checkpoint-validation.md
├── operations/
│   ├── incomplete-operation.md
│   ├── indeterminate-operation.md
│   └── outcome-reconciliation.md
├── restoration/
│   ├── restore-manifest.schema.json
│   ├── restore-result.schema.json
│   └── verification-result.md
└── continuity/
    ├── recovery-objectives-reference.md
    ├── resumed-operation.md
    └── integrity-confirmation.md
```

Recovery specifications shall reference authoritative backup, database, runtime and ledger recovery mechanisms.

### PART XIX — RUNTIME AND STORAGE INTERFACES

### 48\. Runtime

```text
runtime/
├── README.md
├── RUNTIME-INTERFACE-CONTRACT.md
├── execution/
│   ├── execution-request.md
│   ├── execution-result.md
│   ├── execution-status.md
│   └── cancellation.md
├── capabilities/
│   ├── runtime-profile.md
│   ├── supported-operations.md
│   └── available-resources.md
├── tasks/
│   ├── task-reference.md
│   ├── task-progress.md
│   └── task-completion.md
└── lifecycle/
    ├── startup.md
    ├── readiness.md
    ├── draining.md
    └── shutdown.md
```

The runtime remains responsible for execution, scheduling, concurrency and resource management.

### 49\. Storage

```text
storage/
├── README.md
├── STORAGE-CONFORMANCE-CONTRACT.md
├── capabilities/
│   ├── transaction-support.md
│   ├── isolation-support.md
│   ├── durability-support.md
│   └── query-support.md
├── operations/
│   ├── read-semantics.md
│   ├── write-semantics.md
│   ├── atomic-batch.md
│   └── snapshot.md
├── guarantees/
│   ├── persistence.md
│   ├── isolation.md
│   ├── rollback.md
│   └── crash-recovery.md
└── conformance/
    ├── backend-equivalence.md
    ├── exact-money.md
    └── financial-integrity.md
```

SQLite and PostgreSQL implementations shall satisfy applicable shared behavioural guarantees without requiring identical internal database designs.

The authoritative storage traits and database schemas remain in their implementation components.

### PART XX — INTEROPERABILITY AND EXTENSIBILITY

### 50\. Interoperability

```text
interoperability/
├── README.md
├── INTEROPERABILITY-CONTRACT.md
├── profiles/
│   ├── profile.schema.json
│   ├── local.md
│   ├── self-hosted.md
│   ├── distributed.md
│   └── federated.md
├── financial/
│   ├── currency-mapping.md
│   ├── instrument-mapping.md
│   ├── accounting-data-exchange.md
│   └── standards-references.md
└── external/
    ├── format-reference.md
    ├── mapping-reference.md
    └── conformance-evidence.md
```

### 51\. Integrations

```text
integrations/
├── README.md
├── integration-registration.schema.json
├── capability-declaration.schema.json
├── connection-context.schema.json
├── authentication.md
├── request-mapping.md
├── response-mapping.md
├── failure-semantics.md
├── data-provenance.md
└── lifecycle.md
```

### 52\. Extensions

```text
extensions/
├── README.md
├── EXTENSIONS-CONTRACT.md
├── registration/
│   ├── extension.schema.json
│   ├── namespace.md
│   └── ownership.md
├── capabilities/
│   ├── capability-declaration.md
│   ├── interface-declaration.md
│   └── compatibility-declaration.md
├── security/
│   ├── permission-requirements.md
│   ├── isolation-requirements.md
│   └── trust-requirements.md
└── verification/
    ├── registration-validation.md
    ├── compatibility.md
    └── conformance.md
```

New domains, services, Books, protocols and integrations shall be registered through extensible specifications.

No fixed enumeration of every possible future Vimbai capability shall be embedded into the contract architecture.

### PART XXI — IMPORT, EXPORT AND MIGRATION

### 53\. Import

```text
import/
├── README.md
├── import-request.schema.json
├── import-manifest.schema.json
├── import-result.schema.json
├── formats/
│   ├── format-identification.md
│   ├── schema-reference.md
│   └── encoding.md
├── processing/
│   ├── validation.md
│   ├── preview.md
│   ├── mapping.md
│   └── confirmation.md
└── guarantees/
    ├── provenance.md
    ├── duplicate-prevention.md
    ├── reconciliation.md
    └── partial-failure.md
```

### 54\. Export

```text
export/
├── README.md
├── export-request.schema.json
├── export-manifest.schema.json
├── export-result.schema.json
├── formats/
│   ├── structured-data.md
│   ├── tabular-data.md
│   └── document-references.md
├── streaming/
│   ├── incremental-export.md
│   └── resumable-export.md
└── guarantees/
    ├── completeness.md
    ├── precision.md
    ├── portability.md
    └── integrity.md
```

### 55\. Migration

```text
migration/
├── README.md
├── MIGRATION-CONTRACT.md
├── schema-evolution/
│   ├── compatible-migration.md
│   ├── breaking-migration.md
│   └── transformation-reference.md
├── interfaces/
│   ├── legacy-adapters.md
│   ├── replacement-interfaces.md
│   └── coexistence.md
├── execution/
│   ├── migration-plan.schema.json
│   ├── migration-status.schema.json
│   └── migration-result.schema.json
└── verification/
    ├── pre-migration.md
    ├── post-migration.md
    ├── reconciliation.md
    └── rollback-eligibility.md
```

The migration contract shall never authorise rewriting financial history merely to accommodate a new wire format.

### 56\. Localisation

```text
localisation/
├── README.md
├── language-identification.md
├── locale-negotiation.md
├── display-formats.md
├── translation-references.md
├── jurisdiction-context.md
└── canonical-versus-display.md
```

Canonical monetary values, timestamps and identifiers shall remain independent of display language and locale.

### PART XXII — OBSERVABILITY, PERFORMANCE AND RESOURCES

### 57\. Observability

```text
observability/
├── README.md
├── correlation/
│   ├── request-id.md
│   ├── trace-reference.md
│   └── causation-reference.md
├── health/
│   ├── liveness.md
│   ├── readiness.md
│   └── degraded-status.md
├── diagnostics/
│   ├── diagnostic-envelope.schema.json
│   └── safe-disclosure.md
└── telemetry/
    ├── metric-semantics.md
    ├── event-references.md
    └── privacy-boundaries.md
```

### 58\. Performance

```text
performance/
├── README.md
├── PERFORMANCE-CONTRACT.md
├── characteristics/
│   ├── latency.md
│   ├── throughput.md
│   ├── concurrency.md
│   └── scalability.md
├── workloads/
│   ├── local-device.md
│   ├── single-installation.md
│   ├── multi-organisation.md
│   └── distributed.md
└── evidence/
    ├── measurement-method.md
    ├── workload-description.schema.json
    └── benchmark-reference.md
```

Performance guarantees shall be workload-specific and supported by measurements. The specification must not promise unlimited throughput or zero latency.

### 59\. Resources

```text
resources/
├── README.md
├── resource-profile.schema.json
├── limits/
│   ├── configurable-limits.md
│   ├── negotiated-limits.md
│   ├── request-size.md
│   ├── concurrency.md
│   └── memory.md
├── exhaustion/
│   ├── overload-response.md
│   ├── retry-guidance.md
│   └── graceful-degradation.md
└── isolation/
    ├── per-book.md
    ├── per-organisation.md
    └── per-installation.md
```

Vimbai shall avoid arbitrary hardcoded universal operational ceilings while retaining configurable security and resource safeguards.

### PART XXIII — DISCOVERY AND NEGOTIATION

### 60\. Discovery

```text
discovery/
├── README.md
├── discovery.schema.json
├── contract-discovery.md
├── interface-discovery.md
├── version-discovery.md
├── capability-discovery.md
├── local-discovery.md
└── catalog-references.md
```

Discovery must reuse the existing catalogue and must not expose restricted capabilities or private infrastructure details to unauthorised consumers.

### 61\. Negotiation

```text
negotiation/
├── README.md
├── negotiation-request.schema.json
├── negotiation-result.schema.json
├── versions.md
├── capabilities.md
├── formats.md
├── compression.md
├── precision.md
├── security-profiles.md
└── incompatible-capabilities.md
```

Security negotiation shall not permit silent downgrade to an unacceptable security profile.

### 62\. Consumers

```text
consumers/
├── README.md
├── consumer-profile.schema.json
├── compatibility-matrix.schema.json
├── applications/
│   ├── mobile.md
│   ├── desktop.md
│   ├── web.md
│   └── local-runtime.md
├── developer-platform/
│   ├── sdk-generation-inputs.md
│   ├── rust-consumers.md
│   ├── dart-consumers.md
│   └── typescript-consumers.md
└── external/
    ├── integration-consumers.md
    └── independent-installations.md
```

Generated SDK implementations shall remain within the developer platform, consistent with the existing contracts README.

### PART XXIV — GENERATION AND EXISTING XTASK EXPANSION

### 63\. Contract generation specifications

```text
generation/
├── README.md
├── GENERATION-DESIGN.md
├── sources/
│   ├── route-discovery.md
│   ├── handler-attribution.md
│   ├── schema-sources.md
│   └── ownership-sources.md
├── processing/
│   ├── extraction.md
│   ├── normalisation.md
│   ├── reconciliation.md
│   ├── composition.md
│   └── deterministic-output.md
├── outputs/
│   ├── openapi.md
│   ├── schema-bundles.md
│   ├── contract-indexes.md
│   └── publication-manifests.md
└── safeguards/
    ├── no-invented-schemas.md
    ├── handwritten-preservation.md
    ├── incomplete-generation.md
    └── atomic-publication.md
```

### 64\. Existing generator expansion

The existing `rust/xtask/src/openapi.rs` should progressively be modularised when justified by maintainability.

Proposed implementation location:

```text
rust/xtask/src/
├── openapi/
│   ├── mod.rs
│   ├── model.rs
│   ├── discovery.rs
│   ├── attribution.rs
│   ├── normalisation.rs
│   ├── composition.rs
│   ├── generation.rs
│   ├── validation.rs
│   ├── reconciliation.rs
│   └── publication.rs
└── contracts/
    ├── mod.rs
    ├── registry.rs
    ├── schemas.rs
    ├── references.rs
    ├── compatibility.rs
    ├── semantics.rs
    ├── evidence.rs
    ├── conformance.rs
    └── diagnostics.rs
```

The proposed refactoring shall preserve the existing `openapi` module interface and reuse existing gateway, ownership and catalogue scanners.

There shall not be two independent route-discovery implementations.

### 65\. Generation pipeline

Generation shall be reproducible from the same authoritative inputs.

An interrupted generation operation must not publish a partially updated contract collection.

### 66\. Proposed commands

| Command                       | Status   |
| ----------------------------- | -------- |
| xtask openapi                 | Existing |
| xtask openapi --check         | Existing |
| xtask contracts validate      | Proposed |
| xtask contracts compatibility | Proposed |
| xtask contracts coverage      | Proposed |
| xtask contracts conformance   | Proposed |
| xtask contracts impact        | Proposed |
| xtask contracts evidence      | Proposed |
| xtask contracts bundle        | Proposed |
| xtask contracts verify        | Proposed |

The proposed commands are design requirements, not claims of existing implementation.

### PART XXV — VALIDATION, VERIFICATION AND CONFORMANCE

### 67\. Validation

```text
validation/
├── README.md
├── structural/
│   ├── schema-validity.md
│   ├── required-fields.md
│   └── specification-validity.md
├── references/
│   ├── internal-references.md
│   ├── external-references.md
│   └── unresolved-references.md
├── semantic/
│   ├── financial-representations.md
│   ├── operation-semantics.md
│   └── authority-boundaries.md
└── lifecycle/
    ├── version-validation.md
    └── publication-eligibility.md
```

### 68\. Verification

```text
verification/
├── README.md
├── VERIFICATION-DESIGN.md
├── implementation/
│   ├── route-verification.md
│   ├── request-verification.md
│   ├── response-verification.md
│   └── side-effect-verification.md
├── security/
│   ├── authentication.md
│   ├── authorisation.md
│   └── isolation.md
├── financial/
│   ├── exact-money.md
│   ├── ledger-guarantees.md
│   └── reconciliation.md
└── independent/
    ├── reproducibility.md
    ├── evidence-verification.md
    └── verification-report.schema.json
```

### 69\. Conformance

```text
conformance/
├── README.md
├── CONFORMANCE-CONTRACT.md
├── profiles/
│   ├── api-provider.md
│   ├── api-consumer.md
│   ├── event-producer.md
│   ├── event-consumer.md
│   ├── storage-adapter.md
│   ├── local-runtime.md
│   └── federated-peer.md
├── requirements/
│   ├── requirement.schema.json
│   ├── applicability.md
│   └── traceability.md
├── results/
│   ├── result.schema.json
│   ├── passed.md
│   ├── failed.md
│   ├── unsupported.md
│   └── not-tested.md
└── certification/
    ├── certification-policy.md
    ├── evidence-requirements.md
    └── invalidation.md
```

A component shall not receive a conformance certification merely because it successfully parses a schema.

Conformance requires the actual implementation to satisfy the observable behaviour specified by that contract.

### PART XXVI — PROVENANCE, INTEGRITY AND EVIDENCE

### 70\. Provenance

```text
provenance/
├── README.md
├── provenance.schema.json
├── source-reference.schema.json
├── generator-reference.schema.json
├── implementation-revision.md
├── source-digests.md
└── reproducibility.md
```

### 71\. Integrity

```text
integrity/
├── README.md
├── manifest.schema.json
├── digest-references.md
├── signature-references.md
├── tamper-detection.md
├── bundle-verification.md
└── trust-boundaries.md
```

### 72\. Evidence

```text
evidence/
├── README.md
├── evidence.schema.json
├── traceability.schema.json
├── requirements/
│   ├── structural.md
│   ├── behavioural.md
│   ├── financial.md
│   ├── security.md
│   └── compatibility.md
├── reports/
│   ├── coverage.schema.json
│   ├── conformance.schema.json
│   └── readiness.schema.json
└── references/
    ├── test-results.md
    ├── benchmark-results.md
    └── independent-reviews.md
```

Evidence must identify the implementation revision, specification version, verification method and result.

A successful test against an old implementation revision shall not automatically certify a changed implementation.

### PART XXVII — PUBLICATION AND LONG-TERM COMPATIBILITY

### 73\. Publication

```text
publication/
├── README.md
├── PUBLICATION-CONTRACT.md
├── profiles/
│   ├── public.md
│   ├── developer.md
│   ├── internal.md
│   ├── restricted.md
│   └── offline.md
├── bundles/
│   ├── bundle.schema.json
│   ├── manifest.md
│   ├── integrity.md
│   └── completeness.md
└── controls/
    ├── disclosure-review.md
    ├── publication-approval.md
    └── withdrawal.md
```

A complete contract publication may use a single ZIP containing:

```text
Vimbai-Contracts-<version>.zip
├── README.md
├── MANIFEST.json
├── SHA256SUMS
├── specifications/
├── schemas/
├── compatibility/
├── conformance/
└── evidence/
```

The ZIP shall be reproducible where practical and independently verifiable.

### 74\. Releases

```text
releases/
├── README.md
├── release.schema.json
├── release-manifest.schema.json
├── compatibility-summary.md
├── release-verification.md
└── publication-reference.md
```

### 75\. Retirement

```text
retirement/
├── README.md
├── retirement.schema.json
├── deprecation-notice.schema.json
├── replacement-reference.md
├── consumer-impact.md
├── removal-verification.md
└── historical-resolution.md
```

### 76\. Archives

```text
archives/
├── README.md
├── archive-index.schema.json
├── historical-version-reference.md
├── retired-contract-reference.md
└── historical-verification.md
```

Existing Git history and release artifacts should be reused rather than copying every historical specification into the working tree.

### PART XXVIII — TESTS, FIXTURES AND BENCHMARKS

### 77\. Contract test specifications

```text
tests/
├── README.md
├── TEST-DESIGN.md
├── structural/
│   ├── schemas/
│   ├── references/
│   └── openapi/
├── behavioural/
│   ├── commands/
│   ├── queries/
│   ├── errors/
│   └── side-effects/
├── financial/
│   ├── money/
│   ├── ledger/
│   ├── accounting/
│   └── reconciliation/
├── security/
│   ├── identity/
│   ├── authorisation/
│   ├── isolation/
│   └── malformed-input/
├── distributed/
│   ├── concurrency/
│   ├── synchronisation/
│   ├── federation/
│   └── recovery/
├── compatibility/
│   ├── old-consumers/
│   ├── new-consumers/
│   └── mixed-versions/
└── generation/
    ├── reproducibility/
    ├── completeness/
    └── stale-output/
```

Executable tests shall reside in the existing XTASK, application, adapter and domain test suites as appropriate.

This root directory stores portable conformance requirements and test vectors.

### 78\. Fixtures

```text
fixtures/
├── README.md
├── valid/
│   ├── requests/
│   ├── responses/
│   ├── events/
│   └── messages/
├── invalid/
│   ├── malformed/
│   ├── unauthorised/
│   ├── incompatible/
│   └── precision-loss/
├── financial/
│   ├── large-amounts/
│   ├── fractional-amounts/
│   ├── multiple-currencies/
│   └── reconciliation/
├── canonical/
│   ├── serialization/
│   ├── hashes/
│   └── signatures/
└── compatibility/
    ├── legacy/
    └── current/
```

Fixtures shall use synthetic data and shall never contain actual customer financial records or production credentials.

### 79\. Benchmarks

```text
benchmarks/
├── README.md
├── methodology.md
├── workloads/
│   ├── large-specifications/
│   ├── schema-validation/
│   ├── compatibility-analysis/
│   └── bundle-generation/
├── resource-profiles/
│   ├── constrained-device.md
│   └── engineering-environment.md
└── results/
    └── benchmark-result.schema.json
```

### 80\. Examples

```text
examples/
├── README.md
├── api/
├── financial/
├── events/
├── offline/
├── synchronisation/
├── federation/
├── errors/
├── pagination/
├── idempotency/
└── compatibility/
```

Examples shall be validated against the specifications they demonstrate.

### 81\. Documentation

```text
docs/
├── README.md
├── architecture/
│   ├── overview.md
│   ├── authority-boundaries.md
│   └── specification-composition.md
├── engineering/
│   ├── adding-a-contract.md
│   ├── modifying-a-contract.md
│   ├── adding-a-domain.md
│   ├── adding-a-book.md
│   └── reviewing-a-contract.md
├── consumers/
│   ├── consuming-apis.md
│   ├── consuming-events.md
│   ├── handling-errors.md
│   └── compatibility.md
├── operations/
│   ├── generating-contracts.md
│   ├── publishing-contracts.md
│   └── verifying-contracts.md
└── troubleshooting/
    ├── schema-errors.md
    ├── compatibility-errors.md
    ├── unresolved-references.md
    └── conformance-failures.md
```

### PART XXIX — CONTRACT RECORD MODEL

### 82\. Proposed contract metadata

Every registered technical contract should carry machine-readable metadata.

The following is an illustrative proposed record, not an existing repository contract:

```json
{
  "contract_id": "vimbai:contract:accounting.statement",
  "schema_version": "1.0.0",
  "contract_version": "1.0.0",
  "interface_type": "http",
  "owner_reference": "accounting",
  "lifecycle": "draft",
  "implementation_status": "unverified",
  "scope": "book",
  "compatibility": {
    "policy_reference": "api-compatibility-policy"
  },
  "security": {
    "authentication_required": true,
    "authorisation_required": true
  },
  "financial": {
    "exact_money_required": true
  },
  "evidence_references": []
}
```

The final record structure shall be reconciled with the existing catalogue, readiness framework and implementation ownership model.

No contract may claim verified status without valid supporting evidence.

### PART XXX — NORMATIVE INVARIANTS

### 83\. Mandatory system invariants

| ID      | Invariant                                                          |
| ------- | ------------------------------------------------------------------ |
| CTR-001 | Every contract has a stable identity                               |
| CTR-002 | Every contract has an authoritative owner                          |
| CTR-003 | Every published operation is documented                            |
| CTR-004 | Every published contract corresponds to a supported interface      |
| CTR-005 | No duplicate authoritative operation specifications                |
| CTR-006 | Generated schemas must not invent behaviour                        |
| CTR-007 | Handwritten specifications must be preserved                       |
| CTR-008 | Generated outputs must be reproducible                             |
| CTR-009 | All references must resolve                                        |
| CTR-010 | Specification versions must be explicit                            |
| CTR-011 | Breaking changes must be identified                                |
| CTR-012 | Semantic compatibility must be verified                            |
| CTR-013 | Financial amounts must not use floating-point wire representations |
| CTR-014 | Monetary types must reference authoritative common types           |
| CTR-015 | Financial precision must not be silently reduced                   |
| CTR-016 | Rounding boundaries must be explicit                               |
| CTR-017 | Ledger authority must not be duplicated                            |
| CTR-018 | Committed financial history must not be rewritten                  |
| CTR-019 | Transport retries must not duplicate financial postings            |
| CTR-020 | Commit status must be distinguishable from request acceptance      |
| CTR-021 | Unknown outcomes must be explicitly represented                    |
| CTR-022 | Authentication must not rely on unverified client assertions       |
| CTR-023 | Authorisation must be enforced by authoritative components         |
| CTR-024 | Book isolation must be preserved                                   |
| CTR-025 | Organisation isolation must be preserved                           |
| CTR-026 | Sensitive information must not leak through errors                 |
| CTR-027 | Production secrets must not appear in specifications               |
| CTR-028 | Offline authority must be explicitly bounded                       |
| CTR-029 | Synchronisation must preserve financial integrity                  |
| CTR-030 | Federation must preserve installation autonomy                     |
| CTR-031 | Event ordering guarantees must be explicit                         |
| CTR-032 | Event durability claims must be verified                           |
| CTR-033 | Duplicate delivery semantics must be explicit                      |
| CTR-034 | Pagination must not silently truncate collections                  |
| CTR-035 | Query consistency must be declared                                 |
| CTR-036 | Concurrency conflicts must be observable                           |
| CTR-037 | Resource safeguards must be configurable where appropriate         |
| CTR-038 | Resource exhaustion must be reported                               |
| CTR-039 | Unsupported versions must be rejected safely                       |
| CTR-040 | Negotiation must not permit unsafe security downgrade              |
| CTR-041 | Import operations must preserve provenance                         |
| CTR-042 | Export operations must preserve precision                          |
| CTR-043 | Migration must preserve financial integrity                        |
| CTR-044 | Localisation must not alter canonical values                       |
| CTR-045 | Historical interfaces must remain identifiable                     |
| CTR-046 | Retired contracts must not silently reappear                       |
| CTR-047 | Publication must preserve specification integrity                  |
| CTR-048 | Partial generation must not corrupt published outputs              |
| CTR-049 | Evidence must identify the verified implementation revision        |
| CTR-050 | Verification failures must not be hidden                           |
| CTR-051 | Readiness claims must be evidence-based                            |
| CTR-052 | New Books must not require wholesale contract rewrites             |
| CTR-053 | New domains must not require wholesale protocol rewrites           |
| CTR-054 | Extensions must have explicit ownership                            |
| CTR-055 | Contracts must not implement business logic                        |
| CTR-056 | Contracts must not implement cryptographic algorithms              |
| CTR-057 | Contracts must not implement database engines                      |
| CTR-058 | Contracts must not implement SDKs                                  |
| CTR-059 | Contracts must not duplicate the catalogue                         |
| CTR-060 | Contract verification tooling must follow safe-Rust requirements   |

### PART XXXI — IMPLEMENTATION ROADMAP

### 84\. Ordered implementation phases

| Phase | Work                                                                |
| ----- | ------------------------------------------------------------------- |
| 1     | Reconcile existing README and historical references                 |
| 2     | Inspect all existing handwritten contracts                          |
| 3     | Inspect all generated domain specifications                         |
| 4     | Inventory actual contract consumers                                 |
| 5     | Reconcile repository governance requirements                        |
| 6     | Establish master design and responsibility boundaries               |
| 7     | Establish contract metadata and identities                          |
| 8     | Establish ownership references                                      |
| 9     | Establish lifecycle definitions                                     |
| 10    | Expand versioning and compatibility policies                        |
| 11    | Correct invalid OpenAPI path parameters                             |
| 12    | Reconcile authentication representations                            |
| 13    | Introduce canonical shared schemas                                  |
| 14    | Reconcile monetary representations                                  |
| 15    | Establish canonical serialization requirements                      |
| 16    | Expand handwritten behavioural specifications                       |
| 17    | Modularise large generated specifications                           |
| 18    | Establish structured error compatibility                            |
| 19    | Establish complete pagination requirements                          |
| 20    | Reconcile transport and financial idempotency                       |
| 21    | Establish concurrency contracts                                     |
| 22    | Establish consistency contracts                                     |
| 23    | Establish transaction outcome contracts                             |
| 24    | Establish ledger interface guarantees                               |
| 25    | Establish accounting interface guarantees                           |
| 26    | Establish Book applicability contracts                              |
| 27    | Establish organisation scope contracts                              |
| 28    | Establish identity and authorisation contracts                      |
| 29    | Establish security and privacy specifications                       |
| 30    | Establish cryptographic interface specifications                    |
| 31    | Inspect event producers and consumers                               |
| 32    | Establish verified event schemas                                    |
| 33    | Establish streaming and webhook specifications                      |
| 34    | Establish offline interface specifications                          |
| 35    | Establish synchronisation specifications                            |
| 36    | Establish federation specifications                                 |
| 37    | Establish distributed failure semantics                             |
| 38    | Establish resilience and recovery contracts                         |
| 39    | Establish runtime interface contracts                               |
| 40    | Establish cross-backend storage conformance                         |
| 41    | Establish import and export specifications                          |
| 42    | Establish interoperability profiles                                 |
| 43    | Establish extension registration                                    |
| 44    | Establish migration and localisation requirements                   |
| 45    | Establish performance and resource contracts                        |
| 46    | Establish discovery and negotiation                                 |
| 47    | Expand existing XTASK generator                                     |
| 48    | Implement structural validation                                     |
| 49    | Implement compatibility analysis                                    |
| 50    | Implement behavioural conformance verification                      |
| 51    | Establish portable test vectors                                     |
| 52    | Establish provenance and evidence                                   |
| 53    | Establish publication and release verification                      |
| 54    | Verify existing consumer compatibility                              |
| 55    | Verify financial integrity end to end                               |
| 56    | Verify offline and distributed behaviour                            |
| 57    | Perform security conformance verification                           |
| 58    | Perform independent verification                                    |
| 59    | Complete per-file documentation                                     |
| 60    | Assess D4 readiness against the repository's authoritative criteria |

Every phase must preserve existing working interfaces unless an explicitly approved versioned migration is necessary.

### PART XXXII — D4 READINESS GATES

### 85\. Proposed acceptance requirements

Readiness assessment checklist

### 0 / 28

### 0%

Repository inventory reconciled

Existing specifications preserved

Responsibility boundaries verified

Contract ownership resolved

All published routes reconciled

OpenAPI structural validation passed

Request schemas verified

Response schemas verified

Financial wire precision verified

Ledger authority preserved

Authentication contracts verified

Authorisation contracts verified

Book and organisation isolation verified

Error semantics verified

Idempotency semantics verified

Pagination semantics verified

Concurrency semantics verified

Event delivery claims verified

Offline contracts verified

Synchronisation contracts verified

Federation contracts verified

Compatibility checks passed

Cross-backend conformance verified

Deterministic generation verified

Publication integrity verified

Independent evidence available

Per-file documentation completed

Repository-wide D4 criteria satisfied

Reset checklist

This checklist is a proposed component-specific assessment tool. Checking an item manually does not constitute verified evidence or official D4 certification.

### PART XXXIII — PER-FILE DOCUMENTATION STANDARD

### 86\. Documentation requirements

Every authored specification shall document its purpose, ownership, authority, scope, dependencies, input and output representations, invariants, failure semantics, compatibility rules, security implications, verification requirements and implementation references.

Every generated file shall identify its authoritative source, generator, regeneration procedure and verification mechanism.

Machine-readable specifications may use a shared documentation record or schema metadata where individual companion documents would introduce unnecessary duplication.

No file shall exist merely to satisfy a directory count.

### PART XXXIV — FINAL ARCHITECTURAL GUARANTEES

### 87\. Expected system characteristics

Once implemented and verified, the expanded contracts architecture should provide:

| Characteristic      | Expected capability                                       |
| ------------------- | --------------------------------------------------------- |
| Correctness         | Specifications agree with actual implementation behaviour |
| Scalability         | Extensible interfaces and modular specifications          |
| Financial integrity | Exact monetary representation and ledger authority        |
| Security            | Explicit identity, authority and isolation requirements   |
| Resilience          | Defined failure, retry and recovery behaviour             |
| Concurrency         | Explicit ordering and conflict guarantees                 |
| Determinism         | Reproducible specifications and canonical representations |
| Interoperability    | Compatible communication across implementations           |
| Offline-first       | Defined local execution and reconciliation semantics      |
| Self-hosting        | Independent installation compatibility                    |
| Federation          | Negotiated communication between autonomous installations |
| Maintainability     | Reusable schemas and single-source specifications         |
| Extensibility       | New domains and Books without wholesale rewrites          |
| Portability         | Versioned and independently verifiable interfaces         |
| Longevity           | Controlled evolution and historical compatibility         |
| Auditability        | Traceable specification and implementation evidence       |

### 88\. Final non-duplication principle

Common crates

Define authoritative shared types and primitives.

Ledger Core

Preserves authoritative financial truth.

Domain crates

Implement financial and business behaviour.

Platform and runtime

Execute and coordinate system operations.

Catalog

Identifies and indexes capabilities and ownership.

Contracts

Defines observable communication and behavioural agreements.

XTASK

Generates, reconciles and verifies specifications.

The expanded `Vimbai/contracts/` directory shall be the technical agreement layer connecting Vimbai's architecture without becoming another implementation layer.

It must allow Vimbai to evolve across applications, operating environments, financial domains, jurisdictions, organisations and generations of technology while preserving correctness and compatibility.

### 89\. Repository verification status and limitations

| Item                                               | Status                                     |
| -------------------------------------------------- | ------------------------------------------ |
| Repository access                                  | Successful                                 |
| Current commit verified                            | Yes                                        |
| Complete contracts directory inventory             | Verified                                   |
| Existing directory structure preserved in design   | Yes                                        |
| README and four compatibility policies             | Previously read in full at the same commit |
| OpenAPI generator                                  | Previously partially inspected             |
| Contract coverage test file                        | Previously read in full                    |
| Monetary specification                             | Previously partially inspected             |
| Selected accounting and ledger specifications      | Previously partially inspected             |
| All 45 OpenAPI specifications individually audited | Not completed                              |
| Complete repository-wide consumer audit            | Not completed                              |
| Proposed directory architecture                    | Designed                                   |
| Proposed individual specification files            | Not yet authored                           |
| Repository modifications                           | None                                       |
| Executable tests performed                         | None                                       |
| D4 certification                                   | Pending                                    |

The new directory structure, metadata formats and proposed XTASK commands are architectural decisions made for this design. They require reconciliation with the remaining repository files before implementation.

The existing contracts architecture should be expanded in place, not replaced. Its existing generator, handwritten specifications and compatibility guarantees provide a useful foundation for the comprehensive contract system described above.
