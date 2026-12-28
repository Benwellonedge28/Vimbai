**Status:** design specification. It is not evidence that anything described here is implemented.

### VIMBAI CATALOG

### Comprehensive service catalogue, capability discovery, architectural ownership, dependency traceability, lifecycle governance and repository consistency design

| Property                     | Specification                                                                                                |
| ---------------------------- | ------------------------------------------------------------------------------------------------------------ |
| Repository                   | Benwellonedge28/Vimbai                                                                                       |
| Target directory             | Vimbai/catalog/                                                                                              |
| Master design document       | CATALOG-DESIGN.md                                                                                            |
| Normative contract           | CATALOG-CONTRACT.md                                                                                          |
| Architectural classification | Repository-wide architectural metadata and service catalogue                                                 |
| Verified repository commit   | f7c63113af4806289057803d0aef6185f8c61886                                                                     |
| Development strategy         | Expand the existing catalogue                                                                                |
| Target design readiness      | D4                                                                                                           |
| Implementation authority     | Existing safe-Rust XTASK tooling                                                                             |
| Fundamental requirements     | Correctness, extensibility, consistency, discoverability, traceability, interoperability and non-duplication |

### PART I — EXISTING REPOSITORY BASELINE

### 1\. Verified existing directory

I accessed the Vimbai repository through the Repository Manager and retrieved the complete recursive inventory of the root-level [`catalog/` directory](https://github.com/Benwellonedge28/Vimbai/tree/f7c63113af4806289057803d0aef6185f8c61886/catalog).

The directory currently contains 42 files and one subdirectory.

```text
catalog/
├── README.md
├── deregistered-duplicates.json
├── ownership.json
└── services/
    ├── accounting.yaml
    ├── admin.yaml
    ├── alerts.yaml
    ├── analytics.yaml
    ├── assets.yaml
    ├── audit.yaml
    ├── authentication.yaml
    ├── automation.yaml
    ├── banking.yaml
    ├── budgeting.yaml
    ├── cache.yaml
    ├── calculations.yaml
    ├── catalog.yaml
    ├── compliance.yaml
    ├── costing.yaml
    ├── data.yaml
    ├── documents.yaml
    ├── equity.yaml
    ├── events.yaml
    ├── finance.yaml
    ├── identity.yaml
    ├── integrations.yaml
    ├── invoicing.yaml
    ├── kernel.yaml
    ├── multimodal.yaml
    ├── notifications.yaml
    ├── npo.yaml
    ├── partnerships.yaml
    ├── payables.yaml
    ├── payments.yaml
    ├── payroll.yaml
    ├── receivables.yaml
    ├── reporting.yaml
    ├── security.yaml
    ├── sync.yaml
    ├── taxation.yaml
    ├── treasury.yaml
    ├── webhooks.yaml
    └── workflow.yaml
```

Existing files

### 42

Generated domain catalogues

### 38

Services declared in aggregate catalogue

### 143

Aggregate catalogue size

### 83.2 KB

Figures describe the inspected repository snapshot, not independently verified production availability.

### 2\. Important architectural distinction

The root-level `catalog/` directory is not currently a Rust crate.

It is also fundamentally different from the proposed user-facing `rust/crates/domains/catalogue/` component.

| Root catalog/                  | Domain catalogue/                             |
| ------------------------------ | --------------------------------------------- |
| Describes Vimbai itself        | Describes goods and services managed by users |
| Service ownership              | Product ownership                             |
| Application capabilities       | Commercial offerings                          |
| API route inventory            | Product and service classifications           |
| Architectural dependencies     | Commercial catalogue relationships            |
| Component lifecycle            | Product lifecycle                             |
| Repository consistency         | Business operations                           |
| Generated engineering metadata | Authoritative user business records           |

These two components must remain separate.

The root catalogue shall not contain customer products, inventory quantities, selling prices, supplier catalogues or financial transactions.

### 3\. Existing catalogue architecture

The existing [`catalog/README.md`](https://github.com/Benwellonedge28/Vimbai/blob/f7c63113af4806289057803d0aef6185f8c61886/catalog/README.md) establishes that the service catalogue is generated from two existing sources of truth:

* `gateway/go/config/services.json` — the routes the gateway serves, including their order.

* `catalog/ownership.json` — the ownership and target location of each service.

The existing generator is invoked through:

```bash
cargo run -p xtask -- catalog
```

The repository also documents a consistency test:

```text
rust/xtask/tests/catalog_is_current.rs
```

The existing catalogue is therefore already designed to prevent independently maintained service inventories from disagreeing with the actual gateway.

This architectural principle must be preserved throughout the expansion.

### 4\. Existing file responsibilities

| File                         | Responsibility                                                          |
| ---------------------------- | ----------------------------------------------------------------------- |
| README.md                    | Catalogue purpose, generation and authority boundaries                  |
| ownership.json               | Manually maintained architectural ownership metadata                    |
| deregistered-duplicates.json | Services retired as duplicates or replaced by consolidated capabilities |
| services/catalog.yaml        | Generated aggregate service catalogue                                   |
| services/<domain>.yaml       | Generated service inventory grouped by owning domain                    |

The existing ownership file is 13,417 bytes. The deregistered duplicates register is 5,983 bytes.

The aggregate catalogue explicitly identifies itself as generated by XTASK and declares catalogue format version 1.

### 5\. Existing service metadata

The inspected service entries contain fields including:

```yaml
name: financial-integrity-service
domain: kernel
target: rust/crates/kernel/ledger-services
port: 8099
gateway_path: /financial-integrity
auth_required: true
engine: rust
records: false
```

The catalogue also lists the HTTP methods and normalised endpoint paths associated with each service.

The inspected kernel catalogue contains four services:

| Service                        | Owning component |
| ------------------------------ | ---------------- |
| Control account reconciliation | Ledger Services  |
| Double-entry principles        | Ledger Services  |
| Financial integrity            | Ledger Services  |
| Financial state machine        | Ledger Services  |

The existing accounting catalogue declares 13 services.

The kernel ownership declaration explicitly preserves Ledger Core as the sole authority for posting integrity, immutability and the hash chain.

The catalogue describes those responsibilities; it does not implement them.

### 6\. Existing generator and verification architecture

I inspected the existing catalogue generator and its associated verification code:

```text
rust/xtask/
├── src/
│   ├── catalog.rs
│   ├── owners.rs
│   ├── gateway.rs
│   ├── manifests.rs
│   └── main.rs
└── tests/
    └── catalog_is_current.rs
```

The existing `catalog.rs` defines a service row containing:

```rust
pub struct Row {
    pub name: String,
    pub domain: String,
    pub target: String,
    pub port: Option<i64>,
    pub gateway_path: String,
    pub auth_required: bool,
    pub engine: String,
    pub records: bool,
    pub endpoints: Vec<String>,
}
```

This existing structure provides the foundation for the expanded catalogue.

The generator also reads `rust/CALCULATOR-PORT.md` to determine which services are wired to the Rust library. It extracts information from a particular Markdown section rather than treating every mention of a service as proof of implementation.

### 6.1 Existing verification strengths

The inspected `catalog_is_current.rs` already verifies:

* Every routed service appears exactly once.

* Every routed service has an owning domain.

* Ports and paths agree with the gateway.

* The aggregate catalogue matches the generator.

* Individual domain catalogues match the generator.

* Missing and stale domain files are detected.

* The catalogue README matches its generated content.

* Retired Python implementations are not represented as active service engines.

These existing mechanisms shall be expanded, not replaced with competing verification tools.

### 6.2 Existing ownership discovery

The inspected `rust/xtask/src/owners.rs` reveals another important architectural distinction.

Some addresses remain implemented in the consolidated Rust engine even though they no longer have independent gateway service registrations.

The current catalogue primarily describes gateway-routed services. XTASK already has separate ownership discovery logic for engine addresses that are not independently represented in that catalogue.

The expanded catalogue must therefore distinguish:

| Classification  | Meaning                                                             |
| --------------- | ------------------------------------------------------------------- |
| Gateway service | A registered gateway routing entry                                  |
| Engine endpoint | An address implemented by the application engine                    |
| Capability      | A functional operation or group of operations                       |
| Domain          | An architectural responsibility boundary                            |
| Crate           | A Rust compilation and dependency unit                              |
| Deployment unit | An independently deployable executable or workload                  |
| Contract        | A versioned interface specification                                 |
| Retired service | A former service identity that must not be unintentionally restored |

These concepts must never be counted as though they were interchangeable.

### 6.3 Existing README generation

The existing test compares `catalog/README.md` against the generator's `readme_text()` output.

Consequently, expanding the README independently of XTASK would introduce a verification failure.

Any redesign must update the generator and its tests together.

### 7\. Findings register

The following findings distinguish existing design limitations from proposed improvements.

| ID       | Finding                                                                                                                   | Priority               |
| -------- | ------------------------------------------------------------------------------------------------------------------------- | ---------------------- |
| CAT-F001 | Catalogue primarily describes gateway-routed services rather than the complete capability estate                          | High                   |
| CAT-F002 | Ownership metadata is concentrated in one manually maintained JSON file                                                   | Medium                 |
| CAT-F003 | Aggregate service catalogue has grown to over 83 KB                                                                       | Medium                 |
| CAT-F004 | Implementation migration metadata depends partly on parsing Markdown                                                      | High                   |
| CAT-F005 | Engine endpoints without independent gateway registrations require separate ownership discovery                           | High                   |
| CAT-F006 | Existing ownership discovery can encounter mixed-owner endpoint groups                                                    | High                   |
| CAT-F007 | Existing service row lacks an explicit stable capability identifier                                                       | High                   |
| CAT-F008 | Existing service row lacks an explicit lifecycle state                                                                    | High                   |
| CAT-F009 | Authentication requirement is represented by a Boolean, not a complete security contract                                  | High                   |
| CAT-F010 | Record ownership is represented by a Boolean rather than detailed authority references                                    | High                   |
| CAT-F011 | Catalogue format version does not independently identify the release or source revision                                   | High                   |
| CAT-F012 | Existing generated service files do not constitute deployment plans                                                       | Architectural boundary |
| CAT-F013 | No dedicated catalogue schemas directory exists                                                                           | High                   |
| CAT-F014 | No dedicated capability catalogue exists                                                                                  | High                   |
| CAT-F015 | No dedicated component and crate catalogue exists within this directory                                                   | Medium                 |
| CAT-F016 | No dedicated dependency and relationship catalogue exists within this directory                                           | High                   |
| CAT-F017 | No dedicated compatibility catalogue exists                                                                               | High                   |
| CAT-F018 | No dedicated lifecycle history structure exists                                                                           | High                   |
| CAT-F019 | No dedicated provenance and evidence structure exists                                                                     | High                   |
| CAT-F020 | No catalogue-specific normative contract exists                                                                           | High                   |
| CAT-F021 | No explicit distinction between declared, implemented, verified and operational availability in the inspected service row | High                   |
| CAT-F022 | No dedicated Book applicability projection exists                                                                         | High                   |
| CAT-F023 | No dedicated offline capability projection exists                                                                         | High                   |
| CAT-F024 | No dedicated public versus internal catalogue publication structure exists                                                | High                   |
| CAT-F025 | Generator and verification tests depend on existing file locations                                                        | High                   |

The absence of a structure inside `catalog/` does not establish that the corresponding functionality is absent elsewhere in Vimbai.

### PART II — PURPOSE AND ARCHITECTURAL RESPONSIBILITIES

### 8\. Fundamental purpose

The root catalogue shall become Vimbai's comprehensive, machine-readable architectural description and capability discovery foundation.

It shall enable developers, operators, applications, independent installations, auditors and repository tooling to establish:

* What capabilities Vimbai provides.

* Which components own those capabilities.

* Where their implementations reside.

* Which interfaces expose them.

* Which dependencies they require.

* Which Books they apply to.

* Which deployment environments support them.

* Which capabilities operate offline.

* Which capabilities are experimental, implemented, verified, deprecated or retired.

* Which contracts govern them.

* Which security and compatibility requirements apply.

* Which components must be considered when another component changes.

The catalogue shall describe the estate without becoming the estate itself.

### 9\. Architectural position

### Authoritative repository sources

Gateway routes

Rust workspace

Application handlers

API contracts

Book policies

Infrastructure manifests

Ownership metadata

Verification evidence

### Existing XTASK

Discovery, extraction, reconciliation, validation and deterministic generation

### Vimbai Catalog

Services and endpoints

Domains and components

Capabilities and relationships

Lifecycle and compatibility

Applicability and availability

Provenance and evidence

Developers

Operators

Applications

Auditors

Documentation

Independent installations

### 10\. Non-duplication boundaries

| Component          | Authoritative responsibility             | Catalogue responsibility                     |
| ------------------ | ---------------------------------------- | -------------------------------------------- |
| Ledger Core        | Financial integrity and recording        | Describe ownership and supported interfaces  |
| Ledger Services    | Authoritative ledger operations          | Index exposed capabilities                   |
| Accounting         | Accounting principles and workflows      | Describe accounting capabilities             |
| Common crates      | Shared types, standards and calculations | Reference their identities and contracts     |
| Domain crates      | Business capabilities                    | Describe their functional ownership          |
| Domain Catalogue   | User goods and services                  | No ownership of user catalogue records       |
| Runtime            | Application execution                    | Describe supported execution environments    |
| Database adapters  | Persistence and transaction semantics    | Describe supported persistence dependencies  |
| Gateway            | Routing configuration                    | Generate route inventory                     |
| API contracts      | Interface specifications                 | Reference contract versions                  |
| Security           | Security enforcement                     | Reference security requirements              |
| Identity           | Authentication and identity              | Reference identity requirements              |
| RBAC and ABAC      | Authorisation                            | Describe required policy references          |
| Monetization       | Subscription and entitlement policy      | Reference applicable capability availability |
| Intelligence       | Reasoning and recommendations            | Supply discoverable capability metadata      |
| Events             | Event contracts and delivery             | Index event relationships                    |
| Audit              | Authoritative audit evidence             | Reference verification evidence              |
| Infrastructure     | Deployment configuration                 | Generate deployment relationships            |
| Monitoring         | Runtime observation                      | Reference observed health where authorised   |
| XTASK              | Repository analysis and generation       | Store generated metadata                     |
| Scripts            | Operational orchestration                | Reference supported operational procedures   |
| Documentation      | Explanations and guidance                | Index relevant documentation                 |
| Legal and Policies | Legal obligations                        | Reference applicable policy documents        |

The catalogue shall not become a financial calculation engine, service router, security authority, entitlement engine, distributed service registry or alternative application runtime.

### PART III — COMPREHENSIVE DIRECTORY STRUCTURE

### 11\. Proposed expanded root structure

```text
catalog/
├── AGENTS.md
├── README.md
├── CHANGELOG.md
├── CATALOG-DESIGN.md
├── CATALOG-CONTRACT.md
├── RESPONSIBILITY-BOUNDARIES.md
├── AUTHORITY-MATRIX.md
├── CATALOG-REGISTER.md
├── GENERATION-MODEL.md
├── COMPATIBILITY.md
│
├── ownership.json
├── deregistered-duplicates.json
│
├── services/
├── governance/
├── foundation/
├── sources/
├── identity/
├── ownership/
├── domains/
├── components/
├── crates/
├── capabilities/
├── interfaces/
├── endpoints/
├── contracts/
├── relationships/
├── dependencies/
├── data/
├── events/
├── calculations/
├── books/
├── organisations/
├── applicability/
├── entitlements/
├── jurisdictions/
├── standards/
├── security/
├── privacy/
├── runtime/
├── deployment/
├── infrastructure/
├── offline/
├── synchronisation/
├── federation/
├── integrations/
├── extensions/
├── lifecycle/
├── compatibility/
├── availability/
├── readiness/
├── versions/
├── releases/
├── discovery/
├── indexing/
├── projections/
├── publication/
├── localisation/
├── migration/
├── retirement/
├── archives/
├── provenance/
├── integrity/
├── evidence/
├── generation/
├── schemas/
├── validation/
├── verification/
├── tests/
├── fixtures/
├── benchmarks/
├── examples/
└── docs/
```

All newly listed paths are proposed target structures.

The existing `ownership.json`, `deregistered-duplicates.json` and `services/` paths shall remain compatible until all consumers have been reconciled.

No independent Rust crate shall be introduced merely to implement catalogue generation.

### PART IV — CATALOGUE FOUNDATION AND GOVERNANCE

### 12\. Foundation structure

```text
foundation/
├── README.md
├── terminology/
│   ├── service.md
│   ├── capability.md
│   ├── component.md
│   ├── domain.md
│   ├── crate.md
│   ├── endpoint.md
│   └── deployment-unit.md
├── classification/
│   ├── entity-types.json
│   ├── relationship-types.json
│   ├── authority-types.json
│   └── classification-contract.md
├── conventions/
│   ├── naming.md
│   ├── identifiers.md
│   ├── references.md
│   ├── ordering.md
│   └── normalisation.md
└── invariants/
    ├── uniqueness.md
    ├── referential-integrity.md
    ├── deterministic-generation.md
    └── authority-preservation.md
```

The foundation shall define the catalogue's own metadata vocabulary without duplicating financial classifications or common domain types.

### 13\. Governance structure

```text
governance/
├── ownership/
│   ├── catalogue-ownership.md
│   ├── metadata-stewardship.md
│   └── source-ownership.md
├── registration/
│   ├── registration-policy.md
│   ├── registration-requirements.md
│   └── registration-review.md
├── changes/
│   ├── change-classification.md
│   ├── compatibility-review.md
│   ├── architectural-review.md
│   └── ownership-transfer.md
├── approvals/
│   ├── capability-approval.md
│   ├── publication-approval.md
│   └── retirement-approval.md
└── quality/
    ├── metadata-quality.md
    ├── completeness.md
    ├── accuracy.md
    └── evidence-requirements.md
```

A component shall not be registered as production-ready merely because its name, directory or design document exists.

### 14\. Metadata authority model

The catalogue shall distinguish four metadata classes.

| Class         | Meaning                                                |
| ------------- | ------------------------------------------------------ |
| Authoritative | Metadata maintained by its owning component            |
| Derived       | Metadata generated from authoritative sources          |
| Observed      | Metadata established through execution or verification |
| Proposed      | Metadata describing planned capabilities               |

For example, a proposed actuarial capability shall not appear as an implemented service merely because its design document has been approved.

### PART V — AUTHORITATIVE SOURCE MANAGEMENT

### 15\. Sources structure

```text
sources/
├── README.md
├── source-register.json
├── repository/
│   ├── workspace-source.json
│   ├── ownership-source.json
│   ├── architecture-source.json
│   └── governance-source.json
├── applications/
│   ├── gateway-source.json
│   ├── engine-source.json
│   ├── local-runtime-source.json
│   └── client-source.json
├── interfaces/
│   ├── api-contract-source.json
│   ├── event-contract-source.json
│   └── protocol-source.json
├── policies/
│   ├── book-policy-source.json
│   ├── entitlement-source.json
│   ├── security-source.json
│   └── jurisdiction-source.json
├── infrastructure/
│   ├── container-source.json
│   ├── compose-source.json
│   └── kubernetes-source.json
└── verification/
    ├── test-evidence-source.json
    ├── readiness-source.json
    └── release-source.json
```

These source descriptors shall identify authoritative locations and extraction requirements. They shall not contain manually copied implementations or competing inventories.

### 16\. Source precedence

| Metadata                             | Authoritative source             |
| ------------------------------------ | -------------------------------- |
| Gateway routing order                | Gateway configuration            |
| Engine endpoint implementation       | Application route registrations  |
| Service ownership                    | Approved ownership metadata      |
| Crate identity                       | Cargo manifests                  |
| Crate dependencies                   | Cargo dependency resolution      |
| API request and response definitions | Existing API contracts           |
| Book applicability                   | Authoritative Book policy        |
| Entitlement requirements             | Authoritative entitlement policy |
| Deployment configuration             | Infrastructure manifests         |
| Financial guarantees                 | Owning financial components      |
| Implementation readiness             | Verified implementation evidence |
| Release identity                     | Authoritative release metadata   |

Conflicting authoritative information shall produce a validation failure or explicit unresolved finding.

The generator shall not silently choose whichever source produces the most favourable result.

### PART VI — CATALOGUE IDENTITY

### 17\. Identity structure

```text
identity/
├── README.md
├── namespaces/
│   ├── service.json
│   ├── capability.json
│   ├── domain.json
│   ├── component.json
│   ├── interface.json
│   └── extension.json
├── identifiers/
│   ├── identifier-contract.md
│   ├── canonical-identifiers.md
│   └── identity-stability.md
├── aliases/
│   ├── service-aliases.json
│   ├── capability-aliases.json
│   └── historical-aliases.json
├── resolution/
│   ├── resolution-contract.md
│   ├── ambiguity-handling.md
│   └── collision-handling.md
└── history/
    ├── identity-transitions.md
    └── retired-identities.json
```

### 18\. Stable identifiers

A capability shall retain its identity when:

* Its implementation moves to another file.

* Its owning crate is reorganised.

* Its display name is translated.

* Its gateway path changes compatibly.

* Its deployment arrangement changes.

* Its implementation is consolidated with another component.

Illustrative identifiers:

```text
vimbai:domain:accounting
vimbai:capability:accounting.trial_balance
vimbai:capability:accounting.balance_sheet
vimbai:capability:ledger.integrity_verification
vimbai:capability:budgeting.scenario_planning
vimbai:component:kernel.ledger_core
```

These are proposed identifier conventions, not existing registered identifiers.

Identifiers shall not encode mutable implementation details such as port numbers, file locations or subscription prices.

### PART VII — OWNERSHIP ARCHITECTURE

### 19\. Ownership structure

```text
ownership/
├── README.md
├── registry/
│   ├── domain-ownership.json
│   ├── component-ownership.json
│   ├── service-ownership.json
│   └── capability-ownership.json
├── boundaries/
│   ├── kernel.json
│   ├── common.json
│   ├── domains.json
│   ├── platform.json
│   ├── adapters.json
│   ├── applications.json
│   └── infrastructure.json
├── relationships/
│   ├── delegation.json
│   ├── shared-responsibilities.json
│   └── authoritative-ownership.json
├── reconciliation/
│   ├── unowned-components.json
│   ├── ambiguous-ownership.json
│   └── conflicting-ownership.json
└── history/
    ├── ownership-transitions.json
    └── ownership-transfer-contract.md
```

### 20\. Existing ownership file migration

The existing `ownership.json` shall initially remain authoritative.

If ownership metadata is subsequently partitioned into smaller files, the original file shall become a generated compatibility projection only after its consumers are updated.

There must never be two independently editable ownership registries.

### 21\. Ownership rules

Every registered capability shall identify:

| Ownership property    | Requirement                                     |
| --------------------- | ----------------------------------------------- |
| Primary owner         | Exactly one authoritative responsibility owner  |
| Implementation owner  | Component implementing the operation            |
| Interface owner       | Component exposing the operation                |
| Data authority        | Component responsible for authoritative records |
| Supporting components | Referenced dependencies                         |
| Verification owner    | Component responsible for correctness evidence  |

For example, Accounting may expose a journal-related operation while Ledger Core retains authority over posting integrity.

Interface ownership must not be confused with financial authority.

### PART VIII — SERVICE CATALOGUE

### 22\. Expanded services structure

```text
services/
├── README.md
├── catalog.yaml
├── accounting.yaml
├── admin.yaml
├── alerts.yaml
├── analytics.yaml
├── assets.yaml
├── audit.yaml
├── authentication.yaml
├── automation.yaml
├── banking.yaml
├── budgeting.yaml
├── cache.yaml
├── calculations.yaml
├── compliance.yaml
├── costing.yaml
├── data.yaml
├── documents.yaml
├── equity.yaml
├── events.yaml
├── finance.yaml
├── identity.yaml
├── integrations.yaml
├── invoicing.yaml
├── kernel.yaml
├── multimodal.yaml
├── notifications.yaml
├── npo.yaml
├── partnerships.yaml
├── payables.yaml
├── payments.yaml
├── payroll.yaml
├── receivables.yaml
├── reporting.yaml
├── security.yaml
├── sync.yaml
├── taxation.yaml
├── treasury.yaml
├── webhooks.yaml
├── workflow.yaml
│
├── indexes/
│   ├── by-identifier.json
│   ├── by-domain.json
│   ├── by-interface.json
│   ├── by-lifecycle.json
│   └── by-implementation.json
├── routing/
│   ├── gateway-routed.json
│   ├── engine-direct.json
│   ├── internal-only.json
│   └── compatibility-routes.json
├── classifications/
│   ├── stateful.json
│   ├── stateless.json
│   ├── calculation.json
│   └── orchestration.json
└── reconciliation/
    ├── missing-implementations.json
    ├── unreachable-services.json
    ├── ambiguous-routes.json
    └── retired-service-conflicts.json
```

The existing generated files shall be preserved.

New domain files shall be generated from discovered and approved metadata rather than maintained through a fixed domain list.

### 23\. Service registration model

The expanded service metadata should support:

```text
ServiceDescriptor
├── identity
├── canonical_name
├── aliases
├── domain_reference
├── implementation_reference
├── interface_references
├── capability_references
├── ownership_references
├── dependency_references
├── security_contract_references
├── data_authority_references
├── runtime_references
├── deployment_references
├── lifecycle_state
├── implementation_state
├── compatibility_references
├── verification_references
└── provenance
```

The descriptor shall contain references to authoritative definitions rather than copies of their complete contents.

### PART IX — DOMAINS, COMPONENTS AND CRATES

### 24\. Domains structure

```text
domains/
├── index.json
├── kernel/
│   ├── domain.json
│   ├── responsibilities.json
│   └── capability-references.json
├── common/
│   ├── domain.json
│   └── component-references.json
├── financial/
│   ├── index.json
│   └── domain-references.json
├── business/
│   ├── index.json
│   └── domain-references.json
├── institutional/
│   ├── index.json
│   └── domain-references.json
├── platform/
│   ├── index.json
│   └── domain-references.json
└── extensions/
    ├── index.json
    └── registration-contract.md
```

These groupings are navigational projections. They shall not impose a second domain hierarchy on the Rust workspace.

### 25\. Components structure

```text
components/
├── index.json
├── kernel/
│   ├── ledger-core.json
│   └── ledger-services.json
├── common/
│   ├── index.json
│   └── component-references.json
├── domains/
│   ├── index.json
│   └── component-references.json
├── platform/
│   ├── index.json
│   └── component-references.json
├── adapters/
│   ├── index.json
│   └── component-references.json
├── runtime/
│   └── index.json
├── applications/
│   └── index.json
├── infrastructure/
│   └── index.json
└── tooling/
    ├── xtask.json
    └── scripts.json
```

The component catalogue shall describe actual architectural units, including components that are not Rust crates.

### 26\. Crates structure

```text
crates/
├── index.json
├── workspace/
│   ├── members.json
│   ├── packages.json
│   └── feature-references.json
├── classifications/
│   ├── kernel.json
│   ├── common.json
│   ├── domains.json
│   ├── platform.json
│   ├── adapters.json
│   └── runtime.json
├── metadata/
│   ├── crate-identities.json
│   ├── crate-locations.json
│   └── crate-responsibilities.json
├── compatibility/
│   ├── public-interfaces.json
│   └── supported-features.json
└── reconciliation/
    ├── missing-workspace-members.json
    ├── missing-ownership.json
    └── orphaned-components.json
```

Cargo manifests shall remain authoritative for package names, features, dependencies and workspace membership.

### PART X — CAPABILITY CATALOGUE

### 27\. Fundamental capability model

A capability represents something Vimbai can do, independently of how many services, crates or endpoints implement it.

For example:

```text
Capability: Produce a trial balance
    ├── Owner: Accounting
    ├── Financial authority: Ledger Core
    ├── Implementation: Accounting component
    ├── Interface: Applicable accounting contract
    ├── Data dependency: Authoritative ledger records
    └── Verification: Applicable accounting tests
```

The same capability may be available through local execution, an HTTP API or another supported interface without becoming three different capabilities.

### 28\. Capability structure

```text
capabilities/
├── README.md
├── index.json
├── financial/
│   ├── accounting/
│   ├── assets/
│   ├── liabilities/
│   ├── equity/
│   ├── budgeting/
│   ├── costing/
│   ├── finance/
│   ├── investment/
│   ├── treasury/
│   ├── taxation/
│   ├── banking/
│   ├── insurance/
│   ├── actuarial/
│   ├── pensions/
│   └── risk/
├── business/
│   ├── invoicing/
│   ├── receivables/
│   ├── payables/
│   ├── payroll/
│   ├── catalogue/
│   ├── transport/
│   └── workflow/
├── institutional/
│   ├── government/
│   ├── non_profit/
│   ├── partnerships/
│   ├── environmental/
│   ├── compliance/
│   └── audit/
├── information/
│   ├── analytics/
│   ├── reporting/
│   ├── documents/
│   ├── multimodal/
│   ├── intelligence/
│   └── data/
├── platform/
│   ├── identity/
│   ├── security/
│   ├── events/
│   ├── notifications/
│   ├── integrations/
│   ├── automation/
│   └── synchronisation/
├── operational/
│   ├── deployment/
│   ├── backup/
│   ├── restoration/
│   ├── recovery/
│   └── maintenance/
└── extensions/
    ├── index.json
    └── capability-extension-contract.md
```

These categories incorporate Vimbai's wider architectural direction. They are not claims that every listed domain has already been implemented.

### 29\. Nested capability descriptor example

```text
capabilities/
└── financial/
    └── accounting/
        ├── index.json
        ├── recognition/
        │   └── capability-references.json
        ├── measurement/
        │   └── capability-references.json
        ├── statements/
        │   ├── trial-balance.json
        │   ├── balance-sheet.json
        │   ├── income-statement.json
        │   └── cash-flow.json
        ├── reconciliation/
        │   └── capability-references.json
        └── verification/
            └── evidence-references.json
```

The catalogue shall describe these capabilities without implementing accounting recognition, measurement or statement generation.

### 30\. Capability state dimensions

A single status field is insufficient.

| Dimension      | Illustrative states                            |
| -------------- | ---------------------------------------------- |
| Design         | Proposed, specified, approved                  |
| Implementation | Absent, partial, implemented                   |
| Verification   | Unverified, partial, verified, failed          |
| Lifecycle      | Experimental, active, deprecated, retired      |
| Compatibility  | Compatible, conditional, incompatible, unknown |
| Availability   | Available, unavailable, conditional, unknown   |

A capability can be implemented but unverified, verified but unavailable in a particular installation, or deprecated while remaining operational.

These distinctions shall be preserved.

### PART XI — INTERFACES, ENDPOINTS AND CONTRACTS

### 31\. Interfaces structure

```text
interfaces/
├── index.json
├── http/
│   ├── public.json
│   ├── authenticated.json
│   ├── administrative.json
│   └── internal.json
├── local/
│   ├── runtime-interfaces.json
│   └── library-interfaces.json
├── cli/
│   ├── application-commands.json
│   └── operational-commands.json
├── events/
│   ├── producer-interfaces.json
│   └── consumer-interfaces.json
├── synchronisation/
│   └── protocol-references.json
└── extensions/
    └── interface-extension-contract.md
```

Only verified interfaces shall appear as implemented.

### 32\. Endpoints structure

```text
endpoints/
├── index.json
├── gateway/
│   ├── routes.json
│   ├── route-order.json
│   └── forwarding-references.json
├── engine/
│   ├── routes.json
│   ├── handler-references.json
│   └── owner-references.json
├── local/
│   └── supported-endpoints.json
├── compatibility/
│   ├── historical-paths.json
│   └── alias-references.json
└── reconciliation/
    ├── unrouted-endpoints.json
    ├── unimplemented-routes.json
    ├── ambiguous-endpoints.json
    └── contract-mismatches.json
```

The existing XTASK gateway and ownership discovery mechanisms shall supply these projections.

### 33\. Contracts structure

```text
contracts/
├── CATALOG-IDENTITY-CONTRACT.md
├── CATALOG-OWNERSHIP-CONTRACT.md
├── CATALOG-SOURCE-CONTRACT.md
├── CATALOG-GENERATION-CONTRACT.md
├── CATALOG-VALIDATION-CONTRACT.md
├── CATALOG-COMPATIBILITY-CONTRACT.md
├── CATALOG-PUBLICATION-CONTRACT.md
├── CATALOG-EXTENSION-CONTRACT.md
├── references/
│   ├── api-contracts.json
│   ├── event-contracts.json
│   ├── data-contracts.json
│   ├── security-contracts.json
│   └── protocol-contracts.json
└── reconciliation/
    ├── missing-contracts.json
    └── incompatible-contracts.json
```

The root `contracts/` directory remains authoritative for application interface specifications.

The catalogue's own contracts govern catalogue behaviour only.

### PART XII — RELATIONSHIPS AND DEPENDENCIES

### 34\. Relationships structure

```text
relationships/
├── index.json
├── architectural/
│   ├── owns.json
│   ├── implements.json
│   ├── exposes.json
│   ├── delegates-to.json
│   └── depends-on.json
├── financial/
│   ├── financial-authority-references.json
│   └── calculation-owner-references.json
├── interfaces/
│   ├── implements-contract.json
│   ├── publishes-event.json
│   └── consumes-event.json
├── operational/
│   ├── deployed-by.json
│   ├── verified-by.json
│   └── recovered-by.json
└── lifecycle/
    ├── replaces.json
    ├── supersedes.json
    └── aliases.json
```

### 35\. Dependencies structure

```text
dependencies/
├── index.json
├── compile_time/
│   ├── direct.json
│   ├── transitive.json
│   └── feature-dependent.json
├── runtime/
│   ├── required.json
│   ├── optional.json
│   └── conditional.json
├── infrastructure/
│   ├── storage.json
│   ├── networking.json
│   └── execution.json
├── contracts/
│   ├── interface-dependencies.json
│   └── compatibility-dependencies.json
├── analysis/
│   ├── reverse-dependencies.json
│   ├── change-impact.json
│   └── critical-dependencies.json
└── reconciliation/
    ├── unresolved-dependencies.json
    ├── prohibited-dependencies.json
    └── dependency-conflicts.json
```

Dependency analysis shall be implemented in existing repository tooling. The catalogue shall store or publish its results.

### 36\. Change impact discovery

Illustrative dependency impact — not a verified repository dependency graph

### Ledger Core interface change

Direct dependent components

Ledger Services and verified direct consumers

Accounting workflows

Application interfaces

Reporting consumers

Persistence integrations

Affected contracts, tests and releases

This will allow repository tooling to identify potentially affected components before a change is promoted.

The catalogue shall not replace Cargo dependency enforcement or XTASK architectural boundary checks.

### PART XIII — DATA, EVENTS AND CALCULATIONS

### 37\. Data catalogue structure

```text
data/
├── index.json
├── ownership/
│   ├── record-authorities.json
│   ├── data-stewards.json
│   └── projection-owners.json
├── schemas/
│   ├── schema-references.json
│   └── version-references.json
├── classifications/
│   ├── sensitivity-references.json
│   └── retention-policy-references.json
├── lineage/
│   ├── producer-references.json
│   ├── consumer-references.json
│   └── derived-data-references.json
└── persistence/
    ├── backend-references.json
    └── migration-references.json
```

This is a catalogue of data definitions and ownership, not a database of user records.

### 38\. Events structure

```text
events/
├── index.json
├── definitions/
│   ├── event-type-references.json
│   └── event-schema-references.json
├── producers/
│   └── producer-index.json
├── consumers/
│   └── consumer-index.json
├── compatibility/
│   ├── version-references.json
│   └── compatibility-references.json
└── reconciliation/
    ├── missing-event-contracts.json
    └── unresolved-event-owners.json
```

The Events component remains responsible for event processing, delivery, ordering and replay.

### 39\. Calculations structure

```text
calculations/
├── index.json
├── accounting/
│   └── calculation-references.json
├── financial_math/
│   └── calculation-references.json
├── actuarial/
│   └── model-references.json
├── statistics/
│   └── calculation-references.json
├── valuation/
│   └── model-references.json
├── risk/
│   └── model-references.json
└── verification/
    ├── implementation-references.json
    └── test-evidence-references.json
```

The catalogue may describe calculation identifiers, input contracts, output contracts, implementation owners and verification evidence.

It shall not contain calculation formulas as a competing executable source.

### PART XIV — BOOKS AND ORGANISATIONS

### 40\. Books structure

```text
books/
├── README.md
├── index.json
├── common/
│   ├── capability-references.json
│   └── policy-references.json
├── personal/
│   ├── capability-references.json
│   ├── applicability-references.json
│   └── entitlement-references.json
├── household/
│   ├── capability-references.json
│   ├── applicability-references.json
│   └── entitlement-references.json
├── community/
│   ├── capability-references.json
│   ├── applicability-references.json
│   └── entitlement-references.json
├── sole_trader/
│   ├── capability-references.json
│   ├── applicability-references.json
│   └── entitlement-references.json
├── company/
│   ├── capability-references.json
│   ├── applicability-references.json
│   └── entitlement-references.json
└── extensions/
    ├── index.json
    ├── book-registration-contract.md
    └── capability-mapping-contract.md
```

The five initial Book categories reflect the intended product architecture. Actual Book identifiers and availability shall be reconciled with authoritative Book policies.

### 41\. Adding another Book

Adding a new Book shall require only:

* Registration in the authoritative Book component.

* Applicable Book policies.

* References to existing capabilities.

* Registration of genuinely new capabilities, where necessary.

* Generation of the corresponding catalogue projection.

* Verification of applicability and compatibility.

It shall not require rewriting the entire catalogue.

### 42\. Organisations structure

```text
organisations/
├── index.json
├── classifications/
│   ├── organisation-type-references.json
│   └── legal-form-references.json
├── applicability/
│   ├── commercial.json
│   ├── non-profit.json
│   ├── public-sector.json
│   ├── cooperative.json
│   └── international.json
├── relationships/
│   ├── book-policy-references.json
│   └── multi-entity-capability-references.json
└── extensions/
    └── organisation-applicability-contract.md
```

The catalogue shall not contain actual organisation registrations, membership records or customer identities.

### PART XV — APPLICABILITY AND ENTITLEMENTS

### 43\. Applicability structure

```text
applicability/
├── index.json
├── dimensions/
│   ├── book-type.json
│   ├── organisation-type.json
│   ├── jurisdiction.json
│   ├── runtime.json
│   ├── deployment-model.json
│   └── feature-profile.json
├── references/
│   ├── capability-applicability.json
│   └── policy-references.json
└── reconciliation/
    ├── unknown-applicability.json
    └── conflicting-applicability.json
```

### 44\. Entitlements structure

```text
entitlements/
├── index.json
├── references/
│   ├── capability-entitlement-references.json
│   ├── book-entitlement-references.json
│   └── subscription-policy-references.json
├── projections/
│   ├── free-capability-references.json
│   ├── paid-capability-references.json
│   └── conditional-capability-references.json
└── verification/
    ├── missing-entitlement-references.json
    └── policy-consistency.json
```

Monetization shall remain authoritative for subscription prices, trials, entitlements, renewals and restrictions.

The catalogue shall not independently decide whether a user has paid for a capability.

### 45\. Capability visibility versus permission

Capability exists

Catalogue identifies the capability

Book applicability

Authoritative Book policy determines relevance

Entitlement

Authoritative entitlement policy determines eligibility

Security authorisation

Identity and access controls determine permission

Runtime availability

Installation determines operational availability

Execution

Owning application component performs the operation

Discovering a capability does not grant permission to execute it.

### PART XVI — JURISDICTIONS AND STANDARDS

### 46\. Jurisdictions structure

```text
jurisdictions/
├── index.json
├── global/
│   └── capability-references.json
├── regional/
│   └── applicability-index.json
├── national/
│   └── applicability-index.json
├── subnational/
│   └── applicability-index.json
├── references/
│   ├── jurisdiction-identifiers.json
│   ├── regulatory-policy-references.json
│   └── effective-date-references.json
└── extensions/
    └── jurisdiction-registration-contract.md
```

The catalogue shall consume authoritative jurisdiction identifiers rather than maintain a separate hardcoded list of countries.

### 47\. Standards structure

```text
standards/
├── index.json
├── accounting/
│   ├── ifrs-references.json
│   ├── ipsas-references.json
│   └── national-standard-references.json
├── auditing/
│   └── standard-references.json
├── actuarial/
│   └── standard-references.json
├── reporting/
│   └── standard-references.json
├── environmental/
│   └── standard-references.json
├── technical/
│   ├── interoperability-references.json
│   └── security-standard-references.json
└── evidence/
    ├── implementation-evidence.json
    └── conformity-evidence.json
```

The Common Standards and applicable domain components shall remain authoritative for the interpretation and implementation of standards.

A catalogue reference to IFRS or IPSAS shall not constitute a claim of verified compliance.

### PART XVII — SECURITY AND PRIVACY

### 48\. Security structure

```text
security/
├── index.json
├── authentication/
│   ├── requirement-references.json
│   └── identity-contract-references.json
├── authorisation/
│   ├── permission-references.json
│   ├── role-policy-references.json
│   └── attribute-policy-references.json
├── classification/
│   ├── public-metadata.json
│   ├── restricted-metadata.json
│   └── administrative-metadata.json
├── operations/
│   ├── privileged-capability-references.json
│   └── destructive-operation-references.json
├── publication/
│   ├── disclosure-policy-references.json
│   └── sanitisation-requirements.md
└── verification/
    ├── security-reference-consistency.json
    └── disclosure-verification.json
```

### 49\. Privacy structure

```text
privacy/
├── index.json
├── classification/
│   ├── metadata-sensitivity.json
│   └── disclosure-classification.json
├── protection/
│   ├── publication-minimisation.md
│   ├── metadata-redaction.md
│   └── restricted-reference-handling.md
├── sovereignty/
│   ├── installation-scope.md
│   └── jurisdiction-policy-references.json
└── verification/
    ├── secret-exclusion.json
    ├── personal-data-exclusion.json
    └── publication-safety.json
```

### 50\. Security invariants

The catalogue shall never contain:

* Plaintext credentials or private cryptographic keys.

* Customer financial records.

* Authentication tokens.

* Confidential production connection strings.

* Private installation topology in public projections.

* Unauthorised personal information.

* Security bypass instructions presented as supported interfaces.

The existing `auth_required` field shall remain compatible but must not be interpreted as a complete description of authorisation requirements.

### PART XVIII — RUNTIME AND DEPLOYMENT

### 51\. Runtime structure

```text
runtime/
├── index.json
├── execution/
│   ├── local-runtime-references.json
│   ├── server-runtime-references.json
│   └── worker-runtime-references.json
├── environments/
│   ├── operating-system-references.json
│   ├── architecture-references.json
│   └── feature-profile-references.json
├── resources/
│   ├── requirement-references.json
│   └── resource-profile-references.json
└── verification/
    ├── runtime-compatibility.json
    └── execution-evidence.json
```

### 52\. Deployment structure

```text
deployment/
├── index.json
├── units/
│   ├── executable-references.json
│   ├── container-references.json
│   └── workload-references.json
├── mappings/
│   ├── service-to-executable.json
│   ├── capability-to-runtime.json
│   └── component-to-workload.json
├── models/
│   ├── local.json
│   ├── single-host.json
│   ├── self-hosted.json
│   ├── clustered.json
│   └── distributed.json
└── reconciliation/
    ├── orphaned-workloads.json
    ├── missing-runtime-references.json
    └── retired-deployment-conflicts.json
```

### 53\. Infrastructure structure

```text
infrastructure/
├── index.json
├── containers/
│   └── image-references.json
├── compose/
│   └── service-references.json
├── kubernetes/
│   ├── workload-references.json
│   └── configuration-references.json
├── monitoring/
│   └── observation-references.json
├── security/
│   └── protection-references.json
└── storage/
    └── persistence-references.json
```

The existing infrastructure manifests remain authoritative.

### 54\. Logical services versus physical deployments

Accounting service

Budgeting service

Costing service

Financial integrity service

Reporting service

Other logical services

### Consolidated application engine

Multiple logical capabilities may share one executable

Authoritative deployment configuration

Conceptual representation of consolidation; not an exhaustive verified deployment map.

The 143 service registrations in the inspected catalogue do not mean Vimbai requires 143 independently deployed applications.

### PART XIX — OFFLINE, SYNCHRONISATION AND FEDERATION

### 55\. Offline structure

```text
offline/
├── index.json
├── capabilities/
│   ├── fully-local.json
│   ├── conditionally-local.json
│   ├── connectivity-required.json
│   └── unknown.json
├── dependencies/
│   ├── local-data-references.json
│   ├── external-dependency-references.json
│   └── prepared-resource-references.json
├── publication/
│   ├── offline-catalogue-manifest.json
│   └── local-discovery-contract.md
└── verification/
    ├── offline-execution-evidence.json
    └── offline-compatibility.json
```

The catalogue shall be usable locally without requiring a central discovery server.

### 56\. Synchronisation structure

```text
synchronisation/
├── index.json
├── capabilities/
│   ├── synchronisable-capability-references.json
│   └── local-only-capability-references.json
├── compatibility/
│   ├── protocol-version-references.json
│   └── schema-compatibility-references.json
└── metadata/
    ├── snapshot-identity.md
    ├── update-contract.md
    └── stale-metadata-handling.md
```

Synchronisation algorithms, conflict resolution and transaction reconciliation remain outside the catalogue.

### 57\. Federation structure

```text
federation/
├── index.json
├── publication/
│   ├── installation-capability-manifest.md
│   └── disclosure-contract.md
├── compatibility/
│   ├── capability-version-references.json
│   └── protocol-compatibility-references.json
├── authority/
│   ├── installation-namespace.md
│   └── independent-authority.md
└── verification/
    ├── peer-metadata-verification.md
    └── trust-reference-verification.md
```

Independent installations shall be able to publish their supported capability metadata without surrendering operational sovereignty.

The catalogue shall not establish trust between installations or implement federation protocols.

### PART XX — INTEGRATIONS AND EXTENSIONS

### 58\. Integrations structure

```text
integrations/
├── index.json
├── internal/
│   ├── application-references.json
│   ├── domain-references.json
│   └── platform-references.json
├── external/
│   ├── connector-references.json
│   ├── protocol-references.json
│   └── provider-capability-references.json
├── interoperability/
│   ├── import-capability-references.json
│   ├── export-capability-references.json
│   └── format-references.json
└── compatibility/
    ├── version-references.json
    └── verification-references.json
```

### 59\. Extensions structure

```text
extensions/
├── README.md
├── index.json
├── registration/
│   ├── extension-registration-contract.md
│   ├── namespace-registration.md
│   └── ownership-registration.md
├── manifests/
│   ├── component-extension.schema.json
│   ├── capability-extension.schema.json
│   └── book-extension.schema.json
├── compatibility/
│   ├── supported-catalogue-versions.md
│   └── extension-dependency-contract.md
├── security/
│   ├── extension-trust-references.md
│   └── publication-requirements.md
└── verification/
    ├── namespace-validation.md
    └── extension-consistency.md
```

### 60\. Adding another crate or capability

The registration process shall be data-driven.

```text
New component
    ↓
Authoritative component manifest
    ↓
Ownership and capability references
    ↓
XTASK discovery
    ↓
Schema and relationship validation
    ↓
Generated catalogue projections
    ↓
Verification and publication
```

Adding a crate shall not require manually editing every catalogue index.

Registration shall not imply that an extension has been authorised to execute code.

### PART XXI — LIFECYCLE, RETIREMENT AND MIGRATION

### 61\. Lifecycle structure

```text
lifecycle/
├── index.json
├── states/
│   ├── proposed.json
│   ├── experimental.json
│   ├── active.json
│   ├── deprecated.json
│   ├── retired.json
│   └── suspended.json
├── transitions/
│   ├── transition-contract.md
│   ├── activation-requirements.md
│   ├── deprecation-requirements.md
│   └── retirement-requirements.md
└── history/
    ├── capability-transitions.json
    ├── service-transitions.json
    └── component-transitions.json
```

### 62\. Retirement structure

```text
retirement/
├── README.md
├── registry/
│   ├── retired-services.json
│   ├── retired-capabilities.json
│   ├── retired-interfaces.json
│   └── retired-components.json
├── replacements/
│   ├── service-replacements.json
│   ├── capability-replacements.json
│   └── interface-replacements.json
├── protection/
│   ├── prohibited-reregistration.json
│   └── retirement-verification.md
└── evidence/
    ├── retirement-references.json
    └── replacement-verification.json
```

### 63\. Existing deregistered duplicates register

The existing `deregistered-duplicates.json` is architecturally important.

It records services that were deregistered because their responsibilities were duplicated or consolidated elsewhere.

The expanded catalogue shall preserve this negative knowledge.

A retired service identifier should retain:

| Property                | Purpose                            |
| ----------------------- | ---------------------------------- |
| Historical identity     | Recognise former registrations     |
| Retirement reason       | Explain why it was removed         |
| Replacement reference   | Identify surviving capability      |
| Effective revision      | Establish when retirement occurred |
| Compatibility reference | Preserve legitimate old callers    |
| Reregistration policy   | Prevent accidental restoration     |
| Evidence                | Verify consolidation or retirement |

The existing register shall remain authoritative until a coordinated migration establishes a replacement.

### 64\. Migration structure

```text
migration/
├── README.md
├── catalogue_formats/
│   ├── version-1.md
│   ├── migration-contract.md
│   └── compatibility-projection.md
├── ownership/
│   ├── ownership-partitioning.md
│   └── ownership-consumer-migration.md
├── services/
│   ├── existing-service-identities.md
│   └── capability-identity-mapping.md
├── consumers/
│   ├── xtask-migration.md
│   ├── documentation-migration.md
│   └── integration-migration.md
└── verification/
    ├── migration-equivalence.md
    └── historical-reference-preservation.md
```

The expansion shall be an evolution of the existing catalogue, not an unrelated replacement.

### PART XXII — COMPATIBILITY AND AVAILABILITY

### 65\. Compatibility structure

```text
compatibility/
├── index.json
├── catalogue/
│   ├── schema-versions.json
│   └── reader-compatibility.json
├── application/
│   ├── capability-compatibility.json
│   └── interface-compatibility.json
├── releases/
│   ├── upgrade-compatibility.json
│   └── downgrade-compatibility.json
├── runtime/
│   ├── platform-compatibility.json
│   └── feature-compatibility.json
├── protocols/
│   └── protocol-version-references.json
└── verification/
    ├── compatibility-evidence.json
    └── unresolved-compatibility.json
```

### 66\. Availability structure

```text
availability/
├── index.json
├── declared/
│   └── declared-capabilities.json
├── implemented/
│   └── implemented-capabilities.json
├── verified/
│   └── verified-capabilities.json
├── conditional/
│   └── conditional-capabilities.json
├── installation/
│   ├── availability-contract.md
│   └── observation-reference-contract.md
└── reconciliation/
    ├── unknown-availability.json
    └── unavailable-dependencies.json
```

### 67\. Availability semantics

| State       | Meaning                                             |
| ----------- | --------------------------------------------------- |
| Declared    | The capability has been registered                  |
| Implemented | Corresponding implementation has been established   |
| Verified    | Required verification evidence exists               |
| Available   | An authorised installation can currently provide it |
| Conditional | Availability depends on stated prerequisites        |
| Unknown     | Evidence is insufficient                            |
| Unavailable | The capability cannot currently be provided         |

The committed repository catalogue shall not claim live service health merely because a service appears in a generated YAML file.

Runtime availability observations shall come from the authoritative runtime and monitoring interfaces.

### PART XXIII — READINESS AND VERIFICATION EVIDENCE

### 68\. Readiness structure

```text
readiness/
├── index.json
├── design/
│   ├── component-readiness-references.json
│   └── capability-readiness-references.json
├── implementation/
│   ├── implementation-evidence.json
│   └── incomplete-components.json
├── verification/
│   ├── passed-requirements.json
│   ├── failed-requirements.json
│   └── blocked-requirements.json
├── production/
│   ├── production-evidence-references.json
│   └── outstanding-requirements.json
└── history/
    └── readiness-transitions.json
```

Vimbai's existing D0–D7 readiness framework shall remain authoritative.

The catalogue shall reference readiness assessments and supporting evidence without independently inventing readiness definitions or assigning unverified grades.

### 69\. Evidence structure

```text
evidence/
├── repository/
│   ├── REPOSITORY-BASELINE.md
│   ├── FINDINGS-REGISTER.md
│   └── SOURCE-INVENTORY.md
├── generation/
│   ├── generation-evidence.json
│   └── reproducibility-evidence.json
├── ownership/
│   ├── ownership-verification.json
│   └── unresolved-ownership.json
├── interfaces/
│   ├── route-verification.json
│   └── contract-verification.json
├── compatibility/
│   └── compatibility-evidence.json
├── security/
│   └── publication-verification.json
└── readiness/
    ├── design-review.md
    └── readiness-assessment.md
```

Every significant catalogue claim shall be traceable to its source and verification status.

### PART XXIV — VERSIONING AND RELEASES

### 70\. Versions structure

```text
versions/
├── index.json
├── schemas/
│   ├── supported-versions.json
│   └── deprecated-versions.json
├── snapshots/
│   ├── snapshot-contract.md
│   └── snapshot-identity.md
├── compatibility/
│   ├── reader-version-contract.md
│   └── migration-references.json
└── history/
    └── catalogue-version-history.json
```

### 71\. Releases structure

```text
releases/
├── index.json
├── manifests/
│   ├── release-catalogue.schema.json
│   └── release-reference-contract.md
├── capabilities/
│   ├── introduced-capabilities.json
│   ├── changed-capabilities.json
│   └── retired-capabilities.json
├── compatibility/
│   ├── breaking-changes.json
│   └── migration-references.json
└── verification/
    └── release-catalogue-evidence.json
```

### 72\. Independent version dimensions

The following identities shall remain distinct:

| Version                     | Meaning                                |
| --------------------------- | -------------------------------------- |
| Catalogue schema version    | Metadata format                        |
| Catalogue snapshot identity | Particular generated metadata snapshot |
| Repository revision         | Source code identity                   |
| Application release         | Distributed application version        |
| Capability version          | Functional compatibility               |
| API contract version        | Interface compatibility                |
| Database schema version     | Persistence compatibility              |

Changing a catalogue schema shall not automatically change every application capability version.

### PART XXV — DISCOVERY AND INDEXING

### 73\. Discovery structure

```text
discovery/
├── README.md
├── contracts/
│   ├── discovery-contract.md
│   ├── query-contract.md
│   └── result-contract.md
├── queries/
│   ├── by-identity.md
│   ├── by-capability.md
│   ├── by-domain.md
│   ├── by-book.md
│   ├── by-runtime.md
│   └── by-compatibility.md
├── resolution/
│   ├── canonical-resolution.md
│   ├── alias-resolution.md
│   └── ambiguity-resolution.md
└── visibility/
    ├── public-discovery.md
    ├── internal-discovery.md
    └── authorised-discovery.md
```

### 74\. Indexing structure

```text
indexing/
├── indexes/
│   ├── identity-index.json
│   ├── name-index.json
│   ├── alias-index.json
│   ├── capability-index.json
│   ├── domain-index.json
│   ├── component-index.json
│   └── interface-index.json
├── relationships/
│   ├── forward-index.json
│   └── reverse-index.json
├── search/
│   ├── searchable-fields.json
│   ├── classification-index.json
│   └── localisation-references.json
└── integrity/
    ├── index-manifest.json
    └── index-consistency.json
```

Indexes shall be generated, rebuildable and derived from validated metadata.

No independent search server shall be required for ordinary repository or offline catalogue discovery.

### 75\. Example capability discovery

### Illustrative catalogue discovery interface

Demonstration of the proposed discovery model, not a live repository query.

All8 matching capabilities

Trial balance

Accounting · Financial

Balance sheet

Accounting · Financial

Budget scenarios

Budgeting · Financial

Financial integrity verification

Kernel · Verification

Asset depreciation

Assets · Financial

Audit sampling

Audit · Verification

Bank reconciliation

Banking · Financial

Document processing

Multimodal · Information

Applications may consume catalogue metadata through appropriate interfaces to support capability search, contextual navigation and documentation discovery.

Actual user visibility shall still depend on Book applicability, entitlements and security enforcement.

### PART XXVI — PROJECTIONS AND PUBLICATION

### 76\. Projections structure

```text
projections/
├── engineering/
│   ├── component-catalogue.json
│   ├── dependency-catalogue.json
│   └── ownership-catalogue.json
├── application/
│   ├── capability-catalogue.json
│   └── interface-catalogue.json
├── books/
│   └── book-capability-index.json
├── operators/
│   ├── deployment-catalogue.json
│   └── operational-capability-index.json
├── auditors/
│   ├── authority-catalogue.json
│   └── evidence-reference-index.json
├── offline/
│   └── offline-capability-index.json
└── public/
    └── public-capability-catalogue.json
```

Different projections shall present different views of the same validated metadata.

### 77\. Publication structure

```text
publication/
├── README.md
├── formats/
│   ├── json.md
│   ├── yaml.md
│   └── documentation.md
├── audiences/
│   ├── public.md
│   ├── developers.md
│   ├── operators.md
│   └── authorised-auditors.md
├── bundles/
│   ├── catalogue-bundle.schema.json
│   └── bundle-manifest-contract.md
├── protection/
│   ├── disclosure-validation.md
│   └── publication-integrity.md
└── lifecycle/
    ├── publication.md
    ├── supersession.md
    └── withdrawal.md
```

A release catalogue bundle may use the following structure:

```text
vimbai-catalog-<release>.zip
└── catalog/
    ├── MANIFEST.json
    ├── SHA256SUMS
    ├── README.md
    ├── services/
    ├── capabilities/
    ├── components/
    ├── compatibility/
    ├── schemas/
    └── provenance/
```

Published contents shall depend on the audience and applicable disclosure policy.

### PART XXVII — LOCALISATION AND ARCHIVES

### 78\. Localisation structure

```text
localisation/
├── index.json
├── references/
│   ├── capability-label-references.json
│   ├── description-references.json
│   └── terminology-references.json
├── languages/
│   └── supported-language-references.json
├── fallback/
│   └── localisation-fallback-contract.md
└── verification/
    ├── missing-translation-references.json
    └── identifier-preservation.json
```

Translated names shall not change canonical identifiers.

Actual application translations should remain with the authoritative localisation resources.

### 79\. Archives structure

```text
archives/
├── README.md
├── snapshots/
│   └── snapshot-reference-index.json
├── historical/
│   ├── service-history.json
│   ├── capability-history.json
│   └── ownership-history.json
├── retention/
│   └── retention-policy-references.json
└── verification/
    └── historical-integrity.json
```

Git and release artifact storage should be reused for historical snapshots rather than committing unnecessary copies of every generated catalogue.

### PART XXVIII — PROVENANCE AND INTEGRITY

### 80\. Provenance structure

```text
provenance/
├── index.json
├── sources/
│   ├── source-revisions.json
│   ├── source-digests.json
│   └── source-authorities.json
├── generation/
│   ├── generator-identity.json
│   ├── generator-version.json
│   └── generation-inputs.json
├── verification/
│   ├── verification-references.json
│   └── evidence-references.json
└── publication/
    └── publication-provenance.json
```

### 81\. Integrity structure

```text
integrity/
├── manifests/
│   ├── catalogue-manifest.json
│   └── file-inventory.json
├── digests/
│   ├── SHA256SUMS
│   └── digest-contract.md
├── authenticity/
│   ├── signature-references.json
│   └── trust-policy-references.json
└── verification/
    ├── source-integrity.json
    ├── output-integrity.json
    └── snapshot-consistency.json
```

The catalogue shall use established cryptographic implementations and trust mechanisms.

It shall not implement its own hashing, signing or cryptographic key management.

### PART XXIX — GENERATION ARCHITECTURE

### 82\. Generation structure

```text
generation/
├── README.md
├── configuration/
│   ├── generation-profile.json
│   ├── source-references.json
│   └── output-references.json
├── pipeline/
│   ├── source-discovery.md
│   ├── metadata-extraction.md
│   ├── normalisation.md
│   ├── reconciliation.md
│   ├── validation.md
│   ├── projection-generation.md
│   └── publication.md
├── compatibility/
│   ├── existing-generator-contract.md
│   ├── version-1-output-contract.md
│   └── readme-generation-contract.md
└── verification/
    ├── deterministic-generation.md
    ├── stale-output-detection.md
    └── incomplete-generation-handling.md
```

### 83\. Existing XTASK expansion

The existing `rust/xtask/src/catalog.rs` is approximately 17 KB and already contains catalogue generation logic.

As complexity increases, a possible coordinated refactoring is:

```text
rust/xtask/src/
└── catalog/
    ├── mod.rs
    ├── sources.rs
    ├── model.rs
    ├── ownership.rs
    ├── normalisation.rs
    ├── reconciliation.rs
    ├── validation.rs
    ├── generation.rs
    ├── projections.rs
    ├── compatibility.rs
    └── publication.rs
```

This is a proposed expansion of XTASK, outside the root `catalog/` directory.

Existing public functions such as `rows`, `catalog_text`, `domain_texts` and `readme_text` shall remain compatible until their consumers are reconciled.

The existing `owners.rs`, gateway discovery, workspace analysis and manifest verification modules shall be reused rather than copied into the catalogue module.

### 84\. Generation pipeline

* Discover — Locate authoritative repository sources.

* Extract — Read service, component, capability and relationship metadata.

* Normalise — Establish canonical identifiers and metadata formats.

* Reconcile — Detect conflicting ownership, missing routes and incompatible definitions.

* Validate — Enforce schemas, references and architectural invariants.

* Generate — Produce deterministic aggregate and partitioned projections.

* Verify — Compare outputs against expected authoritative sources.

* Publish — Publish a complete, internally consistent catalogue snapshot.

### 85\. Deterministic generation requirements

Given identical authoritative inputs, generator version and generation configuration, the catalogue shall produce identical canonical outputs.

Volatile execution timestamps shall not cause committed catalogue files to change unnecessarily.

Incomplete generation shall not overwrite a previously valid catalogue snapshot.

Publication shall use a staged output and verified snapshot manifest, with recovery procedures appropriate to the underlying filesystem.

### 86\. Proposed command interface

The existing commands shall remain supported:

```bash
cargo run -p xtask -- catalog

cargo run -p xtask -- catalog --check
```

Potential future extensions include:

```bash
cargo run -p xtask -- catalog --validate

cargo run -p xtask -- catalog --explain <identity>

cargo run -p xtask -- catalog --impact <component>

cargo run -p xtask -- catalog --diff <snapshot>

cargo run -p xtask -- catalog --export <profile>
```

The additional commands are proposed interfaces and have not been established as existing XTASK functionality.

### PART XXX — SCHEMAS

### 87\. Schema structure

```text
schemas/
├── README.md
├── foundation/
│   ├── identifier.schema.json
│   ├── reference.schema.json
│   ├── provenance.schema.json
│   └── lifecycle.schema.json
├── services/
│   ├── service.schema.json
│   ├── service-catalogue.schema.json
│   └── route-reference.schema.json
├── architecture/
│   ├── domain.schema.json
│   ├── component.schema.json
│   ├── crate.schema.json
│   └── ownership.schema.json
├── capabilities/
│   ├── capability.schema.json
│   ├── applicability.schema.json
│   └── availability.schema.json
├── interfaces/
│   ├── interface-reference.schema.json
│   └── endpoint.schema.json
├── relationships/
│   ├── relationship.schema.json
│   └── dependency.schema.json
├── compatibility/
│   └── compatibility.schema.json
├── lifecycle/
│   ├── retirement.schema.json
│   └── transition.schema.json
├── publication/
│   ├── snapshot.schema.json
│   └── publication.schema.json
└── evidence/
    ├── evidence-reference.schema.json
    └── verification-result.schema.json
```

### 88\. Proposed capability descriptor

```json
{
  "schema_version": "2.0",
  "identity": "vimbai:capability:accounting.trial_balance",
  "kind": "capability",
  "display_name": "Trial balance",
  "ownership": {
    "domain_ref": "vimbai:domain:accounting",
    "financial_authority_ref": "vimbai:component:kernel.ledger_core"
  },
  "interfaces": [],
  "dependencies": [],
  "applicability_refs": [],
  "entitlement_refs": [],
  "security_contract_refs": [],
  "state": {
    "design": "proposed",
    "implementation": "unknown",
    "verification": "unverified",
    "lifecycle": "experimental"
  },
  "availability": {
    "offline": "unknown",
    "runtime_refs": []
  },
  "evidence_refs": [],
  "provenance": {
    "source_revision": null,
    "source_refs": []
  }
}
```

This example demonstrates the proposed metadata model. Its states do not constitute an assessment of the existing trial balance implementation.

### PART XXXI — VALIDATION AND VERIFICATION

### 89\. Validation structure

```text
validation/
├── rules/
│   ├── identity-rules.md
│   ├── ownership-rules.md
│   ├── reference-rules.md
│   ├── schema-rules.md
│   ├── lifecycle-rules.md
│   ├── compatibility-rules.md
│   └── publication-rules.md
├── profiles/
│   ├── development.json
│   ├── repository.json
│   ├── release.json
│   └── public-publication.json
├── classifications/
│   ├── errors.json
│   ├── warnings.json
│   └── unresolved-findings.json
└── results/
    └── validation-result-contract.md
```

### 90\. Verification structure

```text
verification/
├── sources/
│   ├── source-completeness.md
│   └── source-consistency.md
├── services/
│   ├── gateway-parity.md
│   ├── endpoint-parity.md
│   └── ownership-parity.md
├── architecture/
│   ├── workspace-parity.md
│   ├── dependency-parity.md
│   └── boundary-parity.md
├── capabilities/
│   ├── implementation-evidence.md
│   ├── applicability-consistency.md
│   └── entitlement-reference-consistency.md
├── generation/
│   ├── reproducibility.md
│   ├── stale-file-detection.md
│   └── missing-file-detection.md
├── security/
│   ├── disclosure-verification.md
│   └── secret-exclusion.md
└── lifecycle/
    ├── retirement-enforcement.md
    └── historical-reference-verification.md
```

These directories shall describe catalogue-specific validation and verification requirements. Executable repository verification shall remain in XTASK.

### PART XXXII — SCALABILITY, CONCURRENCY AND RESILIENCE

### 91\. Scalability model

The catalogue shall scale with the number of actual components and capabilities.

It shall not impose fixed architectural ceilings such as:

* A maximum number of Books.

* A maximum number of domains.

* A maximum number of crates.

* A maximum number of capabilities.

* A maximum number of supported jurisdictions.

* A maximum number of integrations.

* A fixed number of deployment models.

Operational resource limits may still be necessary to protect memory, storage and processing capacity. Such limits shall be configurable and explicitly reported.

### 92\. Large catalogue handling

| Requirement             | Approach                                            |
| ----------------------- | --------------------------------------------------- |
| Large metadata estate   | Partitioned generated catalogues                    |
| Fast identifier lookup  | Generated indexes                                   |
| Dependency traversal    | Validated relationship indexes                      |
| Limited memory          | Incremental or streaming processing where supported |
| Repeated generation     | Reuse verified unchanged inputs where safe          |
| Large release snapshots | Manifest-based packaging                            |
| Offline discovery       | Local catalogue snapshots                           |
| New domains             | Data-driven discovery                               |
| Schema evolution        | Versioned compatibility contracts                   |

### 93\. Concurrency requirements

Concurrent catalogue readers shall observe a consistent snapshot.

Concurrent generators shall not produce a mixture of files from different source revisions.

Generation shall use appropriate coordination to prevent conflicting publication operations.

### 94\. Failure handling

| Failure                       | Required outcome                            |
| ----------------------------- | ------------------------------------------- |
| Missing authoritative source  | Generation blocked or explicitly incomplete |
| Invalid ownership reference   | Validation failure                          |
| Duplicate canonical identity  | Validation failure                          |
| Unknown capability state      | Explicit unknown state                      |
| Interrupted generation        | Previous valid snapshot preserved           |
| Stale generated file          | Verification failure                        |
| Invalid schema                | Publication blocked                         |
| Missing verification evidence | Capability not represented as verified      |
| Conflicting metadata          | Explicit reconciliation finding             |
| Unsupported catalogue version | Compatibility error                         |
| Retired service reintroduced  | Repository verification failure             |
| Corrupted catalogue snapshot  | Integrity verification failure              |

The catalogue shall fail closed when metadata is used to establish security-sensitive or release-critical claims.

Failure of catalogue discovery shall not alter authoritative financial records or prevent Ledger Core from preserving financial integrity.

### PART XXXIII — TESTING

### 95\. Tests structure

```text
tests/
├── specifications/
│   ├── identity/
│   ├── ownership/
│   ├── services/
│   ├── capabilities/
│   ├── relationships/
│   └── lifecycle/
├── integration/
│   ├── gateway/
│   ├── engine/
│   ├── workspace/
│   ├── contracts/
│   ├── book_policies/
│   └── infrastructure/
├── compatibility/
│   ├── existing_catalogue/
│   ├── existing_ownership/
│   ├── existing_xtask/
│   └── historical_identifiers/
├── security/
│   ├── secret_exclusion/
│   ├── metadata_disclosure/
│   └── untrusted_sources/
├── resilience/
│   ├── interrupted_generation/
│   ├── incomplete_sources/
│   ├── conflicting_generators/
│   └── corrupted_snapshots/
└── scalability/
    ├── large_capability_sets/
    ├── large_dependency_graphs/
    └── incremental_generation/
```

Catalogue test specifications and fixtures may reside here, while executable Rust tests shall extend the existing XTASK test suite.

### 96\. Fixtures structure

```text
fixtures/
├── services/
│   ├── valid/
│   ├── duplicated/
│   ├── unowned/
│   └── retired/
├── capabilities/
│   ├── valid/
│   ├── incomplete/
│   └── conflicting/
├── relationships/
│   ├── valid/
│   ├── unresolved/
│   └── prohibited/
├── schemas/
│   ├── supported/
│   └── incompatible/
├── snapshots/
│   ├── complete/
│   ├── incomplete/
│   └── corrupted/
└── publication/
    ├── public/
    ├── restricted/
    └── synthetic-secret-detection/
```

Fixtures shall use synthetic metadata and never contain real confidential customer information.

### 97\. Benchmarks structure

```text
benchmarks/
├── generation/
│   ├── full-generation.md
│   └── incremental-generation.md
├── discovery/
│   ├── identity-lookup.md
│   ├── capability-search.md
│   └── dependency-traversal.md
├── resources/
│   ├── memory-consumption.md
│   ├── storage-consumption.md
│   └── constrained-host.md
└── publication/
    ├── snapshot-generation.md
    └── integrity-verification.md
```

Benchmarks shall measure catalogue operations rather than duplicate financial or application benchmarks.

### PART XXXIV — DOCUMENTATION ARCHITECTURE

### 98\. Documentation structure

```text
docs/
├── ARCHITECTURE.md
├── RESPONSIBILITY-BOUNDARIES.md
├── SOURCE-AUTHORITY.md
├── METADATA-MODEL.md
├── INVARIANTS.md
├── GENERATION.md
├── VALIDATION.md
├── DISCOVERY.md
├── COMPATIBILITY.md
├── SECURITY.md
├── PRIVACY.md
├── SCALABILITY.md
├── IMPLEMENTATION-PLAN.md
├── MIGRATION.md
├── READINESS.md
├── architecture/
│   ├── SERVICE-VS-CAPABILITY.md
│   ├── COMPONENT-VS-CRATE.md
│   ├── LOGICAL-VS-PHYSICAL-DEPLOYMENT.md
│   └── AUTHORITATIVE-VS-DERIVED-METADATA.md
├── integration/
│   ├── XTASK.md
│   ├── GATEWAY.md
│   ├── WORKSPACE.md
│   ├── CONTRACTS.md
│   ├── BOOK-POLICIES.md
│   ├── INFRASTRUCTURE.md
│   └── APPLICATIONS.md
├── lifecycle/
│   ├── REGISTRATION.md
│   ├── OWNERSHIP-TRANSFER.md
│   ├── DEPRECATION.md
│   └── RETIREMENT.md
└── components/
    └── [Substantive metadata and file-level design documents]
```

### 99\. Per-file documentation standard

Every substantive metadata file, schema, generated projection and supporting contract shall have traceable documentation specifying:

| Field          | Requirement                                  |
| -------------- | -------------------------------------------- |
| Purpose        | Why the file exists                          |
| Ownership      | Who maintains its authoritative source       |
| Classification | Authoritative, derived, observed or proposed |
| Schema         | Applicable format                            |
| Inputs         | Authoritative sources                        |
| Outputs        | Generated or consumed metadata               |
| Consumers      | Known dependent components                   |
| Relationships  | Relevant entity references                   |
| Invariants     | Mandatory correctness requirements           |
| Security       | Disclosure restrictions                      |
| Compatibility  | Supported versions                           |
| Generation     | Applicable generator                         |
| Verification   | Required validation                          |
| Lifecycle      | Registration and retirement rules            |
| Recovery       | Handling of invalid or missing metadata      |

Generated files should reference shared documentation where appropriate instead of creating hundreds of identical explanatory documents.

### PART XXXV — FUNDAMENTAL NORMATIVE INVARIANTS

### 100\. Catalogue invariants

| ID      | Mandatory requirement                                                              |
| ------- | ---------------------------------------------------------------------------------- |
| CAT-001 | The catalogue shall describe Vimbai's architectural estate                         |
| CAT-002 | The catalogue shall not implement financial business logic                         |
| CAT-003 | Ledger Core shall remain authoritative for financial recording integrity           |
| CAT-004 | The catalogue shall not contain customer financial records                         |
| CAT-005 | The root catalogue shall remain distinct from the user-facing Catalogue domain     |
| CAT-006 | XTASK shall remain authoritative for repository generation                         |
| CAT-007 | Gateway configuration shall remain authoritative for routing                       |
| CAT-008 | Cargo manifests shall remain authoritative for crate definitions                   |
| CAT-009 | Infrastructure shall remain authoritative for deployment configuration             |
| CAT-010 | API contracts shall remain authoritative for interface definitions                 |
| CAT-011 | Every registered entity shall have a canonical identity                            |
| CAT-012 | Canonical identities shall be unique within their applicable namespaces            |
| CAT-013 | Identity shall remain stable across compatible implementation changes              |
| CAT-014 | Every capability shall have an authoritative owner                                 |
| CAT-015 | Interface ownership shall not imply data ownership                                 |
| CAT-016 | Data ownership shall not imply financial posting authority                         |
| CAT-017 | Derived metadata shall identify its source                                         |
| CAT-018 | Conflicting authoritative metadata shall be explicitly reported                    |
| CAT-019 | Generated files shall not be manually maintained                                   |
| CAT-020 | Generation shall be deterministic                                                  |
| CAT-021 | Identical inputs shall produce identical canonical outputs                         |
| CAT-022 | Stale generated metadata shall fail applicable verification                        |
| CAT-023 | Missing generated files shall be detected                                          |
| CAT-024 | Unexpected generated files shall be reconciled                                     |
| CAT-025 | Catalogue schemas shall be versioned                                               |
| CAT-026 | Catalogue snapshots shall have identifiable provenance                             |
| CAT-027 | Catalogue publication shall preserve snapshot consistency                          |
| CAT-028 | Incomplete generation shall not replace a valid snapshot                           |
| CAT-029 | Logical services shall remain distinct from deployment units                       |
| CAT-030 | Capabilities shall remain distinct from endpoints                                  |
| CAT-031 | Crates shall remain distinct from domains                                          |
| CAT-032 | Service counts shall be derived rather than hardcoded                              |
| CAT-033 | Capability counts shall be derived rather than hardcoded                           |
| CAT-034 | Domain counts shall be derived rather than hardcoded                               |
| CAT-035 | New components shall be discoverable without rewriting the catalogue               |
| CAT-036 | New Books shall require only applicable registration and mapping                   |
| CAT-037 | Book policies shall remain authoritative                                           |
| CAT-038 | Entitlement policies shall remain authoritative                                    |
| CAT-039 | Catalogue visibility shall not grant execution permission                          |
| CAT-040 | Security enforcement shall remain with authoritative security components           |
| CAT-041 | Public projections shall exclude restricted metadata                               |
| CAT-042 | Credentials shall never appear in catalogue outputs                                |
| CAT-043 | Customer personal information shall not enter repository metadata                  |
| CAT-044 | Offline catalogue discovery shall not require a central server                     |
| CAT-045 | Offline capability claims shall require supporting evidence                        |
| CAT-046 | Independent installations shall retain sovereignty                                 |
| CAT-047 | Federation metadata shall not establish trust independently                        |
| CAT-048 | Lifecycle state shall remain distinct from implementation state                    |
| CAT-049 | Implementation state shall remain distinct from verification state                 |
| CAT-050 | Verification state shall remain distinct from operational availability             |
| CAT-051 | Unknown information shall remain explicitly unknown                                |
| CAT-052 | Proposed capabilities shall not be represented as implemented                      |
| CAT-053 | Implemented capabilities shall not automatically be represented as verified        |
| CAT-054 | Verified capabilities shall not automatically be represented as operational        |
| CAT-055 | Retired service identities shall remain traceable                                  |
| CAT-056 | Retired duplicates shall not be accidentally restored                              |
| CAT-057 | Replacement relationships shall be explicit                                        |
| CAT-058 | Historical identifiers shall remain resolvable where required                      |
| CAT-059 | Compatibility shall be explicitly represented                                      |
| CAT-060 | Breaking metadata changes shall require migration procedures                       |
| CAT-061 | Existing catalogue consumers shall be reconciled before structural changes         |
| CAT-062 | Existing XTASK verification shall remain functional                                |
| CAT-063 | Catalogue README generation shall remain consistent                                |
| CAT-064 | Existing service ordering semantics shall be preserved                             |
| CAT-065 | Ownership ambiguities shall not be silently resolved                               |
| CAT-066 | Dependency relationships shall reference valid entities                            |
| CAT-067 | Prohibited architectural dependencies shall be reported                            |
| CAT-068 | Catalogue indexes shall remain rebuildable                                         |
| CAT-069 | Catalogue projections shall derive from validated metadata                         |
| CAT-070 | Catalogue failures shall not mutate authoritative application records              |
| CAT-071 | Catalogue integrity shall be independently verifiable                              |
| CAT-072 | Cryptographic algorithms shall not be duplicated                                   |
| CAT-073 | Metadata publication shall respect disclosure requirements                         |
| CAT-074 | Catalogue resource budgets shall be configurable                                   |
| CAT-075 | Concurrent publication shall preserve snapshot integrity                           |
| CAT-076 | Documentation shall distinguish current and proposed architecture                  |
| CAT-077 | Readiness claims shall reference verified evidence                                 |
| CAT-078 | Unsupported capabilities shall not be advertised as available                      |
| CAT-079 | Empty placeholder registrations shall not count as implemented capabilities        |
| CAT-080 | Mandatory catalogue verification failures shall block applicable release promotion |

### PART XXXVI — EXISTING STRUCTURE MIGRATION

### 101\. Existing file reconciliation

| Existing path                          | Proposed treatment                                   |
| -------------------------------------- | ---------------------------------------------------- |
| catalog/README.md                      | Expand through existing README generator             |
| catalog/ownership.json                 | Preserve as authority until coordinated partitioning |
| catalog/deregistered-duplicates.json   | Preserve and expand retirement semantics             |
| catalog/services/catalog.yaml          | Preserve aggregate compatibility projection          |
| catalog/services/<domain>.yaml         | Preserve generated domain projections                |
| rust/xtask/src/catalog.rs              | Expand existing generator                            |
| rust/xtask/src/owners.rs               | Reuse existing ownership discovery                   |
| rust/xtask/tests/catalog_is_current.rs | Expand existing consistency tests                    |

No existing generated catalogue shall be deleted simply because a new projection has been introduced.

### 102\. Migration strategy

* Preserve the existing catalogue and establish a verified baseline.

* Discover every existing catalogue consumer.

* Introduce versioned schemas and explicit metadata authority contracts.

* Extend the existing generator with stable identities and capability metadata.

* Generate new projections alongside compatible existing outputs.

* Reconcile all consumers and verify semantic equivalence.

* Promote the expanded catalogue after mandatory verification.

* Retire obsolete representations only when compatibility requirements permit.

### PART XXXVII — IMPLEMENTATION ROADMAP

### 103\. Dependency-first implementation sequence

| Phase | Required work                                                      |
| ----- | ------------------------------------------------------------------ |
| 1     | Complete inspection of all existing catalogue files                |
| 2     | Complete inspection of the existing generator                      |
| 3     | Complete repository-wide catalogue consumer discovery              |
| 4     | Reconcile repository governance and applicable ADRs                |
| 5     | Establish responsibility boundaries                                |
| 6     | Establish source authority matrix                                  |
| 7     | Establish catalogue terminology                                    |
| 8     | Establish stable identity conventions                              |
| 9     | Establish schema versioning                                        |
| 10    | Establish metadata classification                                  |
| 11    | Extend ownership validation                                        |
| 12    | Reconcile existing ownership ambiguities                           |
| 13    | Extend existing service metadata                                   |
| 14    | Reconcile gateway and engine endpoint inventories                  |
| 15    | Preserve existing gateway ordering                                 |
| 16    | Establish domain catalogue                                         |
| 17    | Establish component catalogue                                      |
| 18    | Establish crate catalogue                                          |
| 19    | Establish capability identity model                                |
| 20    | Establish capability registration                                  |
| 21    | Establish interface references                                     |
| 22    | Establish contract references                                      |
| 23    | Establish relationship metadata                                    |
| 24    | Establish dependency projections                                   |
| 25    | Establish change-impact projections                                |
| 26    | Establish data authority references                                |
| 27    | Establish event references                                         |
| 28    | Establish calculation references                                   |
| 29    | Replace fragile implementation-status extraction where appropriate |
| 30    | Establish Book applicability projections                           |
| 31    | Establish organisation applicability projections                   |
| 32    | Establish entitlement references                                   |
| 33    | Establish jurisdiction references                                  |
| 34    | Establish standards references                                     |
| 35    | Establish security metadata classification                         |
| 36    | Establish privacy and disclosure requirements                      |
| 37    | Establish runtime projections                                      |
| 38    | Establish deployment mappings                                      |
| 39    | Establish infrastructure reconciliation                            |
| 40    | Establish offline capability metadata                              |
| 41    | Establish synchronisation references                               |
| 42    | Establish federation boundaries                                    |
| 43    | Establish extension registration                                   |
| 44    | Establish lifecycle transitions                                    |
| 45    | Expand retired service metadata                                    |
| 46    | Establish compatibility projections                                |
| 47    | Establish availability semantics                                   |
| 48    | Establish readiness references                                     |
| 49    | Establish snapshot versioning                                      |
| 50    | Establish release catalogue manifests                              |
| 51    | Establish discovery contracts                                      |
| 52    | Establish generated indexes                                        |
| 53    | Establish audience-specific projections                            |
| 54    | Establish offline publication bundles                              |
| 55    | Establish localisation references                                  |
| 56    | Establish historical snapshot references                           |
| 57    | Establish provenance and integrity manifests                       |
| 58    | Establish safe publication coordination                            |
| 59    | Extend deterministic generation                                    |
| 60    | Extend catalogue validation                                        |
| 61    | Extend existing XTASK tests                                        |
| 62    | Establish catalogue-specific fixtures                              |
| 63    | Establish security verification                                    |
| 64    | Establish resilience verification                                  |
| 65    | Establish scalability benchmarks                                   |
| 66    | Reconcile existing README generation                               |
| 67    | Reconcile all catalogue consumers                                  |
| 68    | Complete substantive per-file documentation                        |
| 69    | Complete independent D4 design review                              |
| 70    | Begin controlled implementation promotion                          |

### PART XXXVIII — D4 DESIGN READINESS

### 104\. Design readiness checklist

Catalogue D4 review gates

### 0/25

### 0%

Complete existing catalogue inspection

Complete generator inspection

Complete consumer inventory

Repository governance reconciled

Source authority matrix

Stable identity contract

Ownership contract

Service and endpoint contracts

Component and crate contracts

Capability registration contract

Dependency and relationship contracts

Book and entitlement boundaries

Security and privacy contracts

Runtime and deployment mappings

Offline and federation boundaries

Lifecycle and retirement contracts

Compatibility and versioning contracts

Discovery and indexing contracts

Publication and provenance contracts

Deterministic generation design

Scalability and resilience design

Existing consumer compatibility

Verification and testing design

Substantive per-file documentation

Independent D4 design approval

Copy review checklistManual review checklist, not an automated readiness assessment.

### 105\. Acceptance scenarios

| Scenario                                         | Required outcome                                         |
| ------------------------------------------------ | -------------------------------------------------------- |
| New crate added                                  | Discovered from authoritative workspace metadata         |
| New domain added                                 | Registered without rewriting unrelated domains           |
| New Book introduced                              | Applicable capability projection generated               |
| Service renamed                                  | Stable identity and compatibility preserved              |
| Gateway path changed                             | Catalogue regenerated from authoritative configuration   |
| Service removed                                  | Lifecycle and retirement metadata reconciled             |
| Retired duplicate reintroduced                   | Verification fails                                       |
| Capability has no owner                          | Validation fails                                         |
| Two components claim primary ownership           | Conflict explicitly reported                             |
| Capability design exists without implementation  | Classified as proposed                                   |
| Implementation exists without tests              | Not classified as verified                               |
| Service implemented but unavailable locally      | Availability represented accurately                      |
| Contract missing                                 | Applicable validation fails                              |
| Catalogue manually edited                        | Generator consistency verification fails                 |
| Source metadata changes                          | Derived outputs become stale until regenerated           |
| Generator interrupted                            | Previous valid snapshot preserved                        |
| Two generators execute concurrently              | No mixed snapshot published                              |
| Restricted metadata appears in public projection | Publication blocked                                      |
| Catalogue accessed offline                       | Local discovery remains available                        |
| New jurisdiction introduced                      | Authoritative applicability references consumed          |
| Subscription policy changes                      | Derived applicability updated without duplicating policy |
| Application deployment consolidated              | Logical capability identities remain stable              |
| Catalogue corrupted                              | Integrity verification fails                             |
| Catalogue unavailable                            | Financial recording integrity remains unaffected         |

### PART XXXIX — EXPECTED IMPACT ON VIMBAI

### 106\. What the expanded catalogue will enable

Capability discovery

Find what Vimbai supports without manually searching every crate.

Architectural visibility

Understand ownership, relationships and dependencies.

Change impact analysis

Identify components potentially affected by repository changes.

Stronger consistency

Detect conflicting metadata and accidental duplicate services.

Book-aware discovery

Present capabilities relevant to the applicable Book.

Offline discovery

Use verified local catalogue snapshots.

Deployment visibility

Distinguish logical services from actual workloads.

Lifecycle traceability

Preserve historical identities and retirement information.

Verification transparency

Distinguish planned, implemented and verified capabilities.

Extensibility

Register additional components without redesigning the estate.

Sovereign installations

Describe independently supported capabilities.

Intelligent discovery

Provide structured metadata to authorised Vimbai Intelligence consumers.

### 107\. Relationship with Vimbai Intelligence

The catalogue can provide Vimbai Intelligence with structured knowledge about Vimbai itself.

For example, a user could ask:

* Can Vimbai prepare a cash flow statement?

* Which capabilities are available offline?

* What financial reports are applicable to my Book?

* Which capabilities support a transport operator?

* Can my organisation use a particular accounting standard?

* Which features are available in my installation?

The Intelligence component could consume validated catalogue metadata and applicable authoritative policies to answer these questions.

The catalogue would provide discoverable facts and references. Intelligence would remain responsible for reasoning and contextual recommendations.

### PART XL — REPOSITORY EVIDENCE AND COMPLETION STATUS

### 108\. Repository sources

All repository inspections in this response were pinned to:

```text
f7c63113af4806289057803d0aef6185f8c61886
```

| Repository source                    | Inspection status            |
| ------------------------------------ | ---------------------------- |
| catalog/                             | Complete recursive inventory |
| catalog/README.md                    | Completely read              |
| catalog/ownership.json               | First 3,000 characters       |
| catalog/deregistered-duplicates.json | First 3,000 characters       |
| catalog/services/catalog.yaml        | First 3,000 characters       |
| catalog/services/accounting.yaml     | First 3,000 characters       |
| catalog/services/kernel.yaml         | Completely read              |
| XTASK catalogue generator            | First 4,500 characters       |
| XTASK catalogue consistency tests    | First 4,500 characters       |
| XTASK ownership discovery            | First 4,500 characters       |
| XTASK manifest verification          | First 3,000 characters       |
| XTASK main entry point               | First 3,000 characters       |
| Gateway service configuration        | First 4,500 characters       |

### 109\. Design completion status

Existing files inventoried

### 42

Declared service registrations

### 143

Identified findings

### 25

Normative invariants

### 80

Implementation phases

### 70

D4 review gates

### 25

Independent D4 approval

Pending

### 110\. Outstanding work and limitations

The complete directory inventory was retrieved from the actual repository. Relevant existing catalogue, gateway and XTASK files were inspected before establishing this design.

However, I have not completely read all 42 catalogue files, the entire generator, every ownership mapping, all applicable ADRs or every repository-wide consumer.

Consequently:

* The proposed directory hierarchy is a target architecture, not an inventory of existing implementations.

* Proposed capability identifiers, schemas and commands require further reconciliation.

* The 143 service registrations are the count declared by the existing generated catalogue, not a verified count of all Vimbai capabilities.

* The proposed supporting files have been specified but not individually authored.

* No repository files have been modified.

* No executable tests have been run.

* Independent D4 readiness has not been established.

The decisions to preserve existing catalogue paths, expand XTASK rather than introduce another generator, and distinguish capabilities from services and deployment units are architectural recommendations based on the inspected repository.

### PART XLI — FINAL ARCHITECTURAL PRINCIPLE

### 111\. Vimbai's architectural knowledge foundation

| Component         | Fundamental responsibility                                     |
| ----------------- | -------------------------------------------------------------- |
| Ledger Core       | Preserve financial truth                                       |
| Accounting        | Interpret and process financial activity                       |
| Domain components | Implement business capabilities                                |
| Common components | Provide shared financial and technical foundations             |
| Runtime           | Execute application capabilities                               |
| Security          | Enforce security requirements                                  |
| Infrastructure    | Define operational environments                                |
| XTASK             | Analyse, reconcile and verify the repository                   |
| Scripts           | Orchestrate operational procedures                             |
| Intelligence      | Reason over authorised information                             |
| Catalog           | Describe, classify, index and connect the architectural estate |

The expanded `catalog/` directory should become Vimbai's authoritative architectural metadata hub and capability discovery foundation, while preserving the underlying authority of every component it describes.

Adding another crate, Book, financial domain, jurisdiction, standard, integration, runtime or deployment environment shall not require rewriting the entire catalogue.

Instead, the relevant authoritative metadata shall be registered, discovered, reconciled, verified and incorporated into the appropriate generated projections.

The catalogue shall describe what Vimbai is, what Vimbai can do, who owns each capability, how capabilities relate, and what evidence establishes their correctness — without becoming a duplicate implementation of Vimbai itself.
