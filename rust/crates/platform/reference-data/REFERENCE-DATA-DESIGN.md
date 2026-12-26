**Status:** design specification. It is not evidence that anything described here is implemented.

### VIMBAI REFERENCE DATA

### Comprehensive system design specification

Proposed crate: `rust/crates/platform/reference-data/` Proposed package: `vimbai_reference_data` Design document: `REFERENCE-DATA-DESIGN.md` Implementation language: Safe Rust Architectural layer: Platform Target design readiness: D4 Architecture: Universal, extensible, versioned, independently verifiable, offline-first, sovereign and distributed.

### PART I — PURPOSE AND REPOSITORY VERIFICATION

### 1\. Purpose

Vimbai Reference Data shall provide the universal infrastructure for acquiring, validating, registering, versioning, distributing, updating, preserving and resolving reference datasets throughout Vimbai.

For Vimbai to operate anywhere across the world, it must understand different currencies, languages, jurisdictions, calendars, accounting standards, taxation frameworks, financial instruments, measurement units, industries, commodities and economic environments.

However, Vimbai must not require a complete software rewrite or application release whenever a country introduces a new currency, a government changes a regulation, an international organisation updates a classification or a jurisdiction introduces a new reporting requirement.

The fundamental architectural principle shall be:

One reference-data infrastructure. Independent semantic authorities. Versioned datasets. Worldwide extensibility. Historical reproducibility. Offline availability.

### 2\. Actual repository inspection

I accessed the actual Vimbai repository through the Repository Manager and inspected its current platform and common directory inventories.

| Property                           | Verified information                     |
| ---------------------------------- | ---------------------------------------- |
| Repository                         | Benwellonedge28/Vimbai                   |
| Inspected commit                   | 91427c8d1ffdf3bb6fcc94fa570353895881332c |
| Platform inventory                 | 119 entries                              |
| Common inventory                   | 49 entries                               |
| Reference Data directory           | Does not currently exist                 |
| Capabilities design                | Now exists                               |
| Common internationalisation design | Exists                                   |

[View the inspected repository](https://github.com/Benwellonedge28/Vimbai/tree/91427c8d1ffdf3bb6fcc94fa570353895881332c/rust/crates).

The Reference Data crate shall therefore be a new crate that consolidates appropriate dataset-management responsibilities without replacing existing common foundations.

### 3\. Existing common infrastructure

The inspected repository contains the following common structure:

```text
rust/crates/common/
├── Cargo.toml
├── actuarial/
│   └── ACTUARIAL-DESIGN.md
├── calendar/
│   └── CALENDAR-DESIGN.md
├── classification/
│   └── CLASSIFICATION-DESIGN.md
├── commodities/
│   └── COMMODITIES-DESIGN.md
├── contracts/
│   └── CONTRACTS-DESIGN.md
├── currency/
│   └── CURRENCY-DESIGN.md
├── economic_events/
│   └── ECONOMIC-EVENTS-DESIGN.md
├── financial_instruments/
│   └── FINANCIAL-INSTRUMENTS.md
├── financial_math/
│   └── FINANCIAL-MATH-DESIGN.md
├── internationalisation/
│   └── INTERNATIONALISATION-DESIGN.md
├── jurisdiction/
│   └── JURISDICTION-DESIGN.md
├── market_data/
│   └── MARKET-DATA-DESIGN.md
├── standards/
│   └── STANDARDS-DESIGN.md
├── statistics/
│   └── STATISTICS-DESIGN.md
├── units/
│   └── UNITS-DESIGN.md
├── valuation/
│   └── VALUATION-DESIGN.md
├── src/
│   ├── clock.rs
│   ├── currencies.rs
│   ├── dates.rs
│   ├── document_money.rs
│   ├── fx.rs
│   ├── hash.rs
│   ├── ids.rs
│   ├── iso_currencies.rs
│   ├── ledger.rs
│   ├── lib.rs
│   ├── money.rs
│   ├── normal.rs
│   └── numbers.rs
└── tests/
    └── secret.rs
```

This is particularly important because Vimbai already has currency, exchange-rate, date, money and normalisation implementations alongside extensive proposed common foundations.

Reference Data must not reimplement those foundations.

Its responsibility shall be managing the datasets consumed by them.

### 4\. Verified existing implementations and architectural gaps

### 4.1 Currency reference data

I inspected the source of:

* [`common/src/iso_currencies.rs`](https://github.com/Benwellonedge28/Vimbai/blob/91427c8d1ffdf3bb6fcc94fa570353895881332c/rust/crates/common/src/iso_currencies.rs)

* [`common/src/currencies.rs`](https://github.com/Benwellonedge28/Vimbai/blob/91427c8d1ffdf3bb6fcc94fa570353895881332c/rust/crates/common/src/currencies.rs)

The existing currency catalogue defines:

```rust
pub struct IsoCurrency {
    pub code: &'static str,
    pub name: &'static str,
    pub minor_units: i64,
}
```

It maintains currency information in a statically compiled array:

```rust
pub const ISO_4217: &[IsoCurrency] = &[
    // Currency records
];
```

This establishes an existing foundation that must be preserved and expanded.

However, a statically compiled currency catalogue creates limitations for worldwide operation.

| Requirement                | Existing inspected implementation         | Proposed expansion                 |
| -------------------------- | ----------------------------------------- | ---------------------------------- |
| Currency identification    | Static currency codes                     | Versioned currency datasets        |
| Currency precision         | Minor units in catalogue                  | Effective-dated precision metadata |
| New currencies             | Source catalogue modification             | Approved dataset update            |
| Historical currencies      | Coverage requires verification            | Historical dataset preservation    |
| Dataset provenance         | Not represented in inspected record type  | Source and release evidence        |
| Runtime updates            | Static compiled array                     | Validated dataset activation       |
| Historical reproducibility | No version field in inspected record type | Explicit dataset references        |

Another important finding is the existing function:

```rust
pub fn decimal_places(code: &str) -> i64 {
    find(code).map_or(2, |one| one.minor_units)
}
```

This function defaults to two decimal places for an unknown currency. The source documents that callers are expected to have validated the currency beforehand.

That assumption must be audited across all consumers.

The future authoritative currency interface must distinguish unknown currency metadata from an actual two-decimal currency. Reference Data shall supply the approved metadata, while Currency shall own its interpretation.

### 4.2 Exchange-rate infrastructure

The inspected `common/src/fx.rs` already implements exchange-difference and translation responsibilities, including:

```rust
pub struct Rates {
    pub closing: Money,
    pub average: Money,
    pub historical: Money,
}
```

Reference Data must not reproduce exchange-difference calculations.

It shall manage applicable dataset releases and their provenance, while Currency, Market Data and Accounting retain responsibility for rate semantics, selection rules and financial treatment.

### 4.3 Calendar infrastructure

The inspected `common/src/dates.rs` already contains shared date functions such as:

```rust
pub fn month_of(date: &str) -> Option<String>;

pub fn day_of(value: &str) -> Option<i64>;

pub fn days_between(
    later: &str,
    earlier: &str,
) -> Option<i64>;
```

Reference Data shall provide versioned calendar datasets, holiday schedules and time-zone resources.

Calendar shall remain responsible for date interpretation, business-day calculations and calendar semantics.

### 4.4 Existing specialist design documents

I also inspected the opening sections of the existing designs for Currency, Jurisdiction, Market Data, Internationalisation and Capabilities.

The new Reference Data design must reconcile their dataset acquisition, provenance, registration, packaging and update responsibilities.

In particular, the existing Market Data design already proposes observation acquisition and historical reproduction. Reference Data must not become a competing market-data engine.

### 5\. Why Reference Data belongs under Platform

The repository's dependency rules distinguish common vocabulary from stateful platform infrastructure.

Reference Data requires operational responsibilities including:

* Dataset acquisition and installation.

* Persistent dataset registration.

* Update coordination.

* Version activation and retirement.

* Offline distribution.

* Source trust management.

* Dataset recovery.

* Administrative governance.

These responsibilities belong under Platform rather than Common.

The existing dependency rules prohibit common foundations from depending on platform crates.

Consequently, Common must receive immutable reference-data snapshots or typed inputs through approved interfaces. It must never import `vimbai_reference_data` directly.

### PART II — UNIVERSAL REFERENCE DATA ARCHITECTURE

### 6\. Architectural model

### Reference data sources

International standards bodies

National authorities

Central banks

Statistical agencies

Approved data providers

Organisation-defined datasets

Historical archives

Offline data packages

### Vimbai Reference Data

Acquisition · Validation · Provenance · Registry · Versioning · Distribution · Historical preservation

Currency

Jurisdiction

Calendar

Internationalisation

Classification

Standards

Financial Instruments

Units and Commodities

Market Data

Actuarial and Statistics

### Financial and operational domains

Accounting · Taxation · Payroll · Insurance · Banking · Treasury · Reporting · Other domains

### Independent Ledger Core

Financial integrity remains independent of dataset acquisition and distribution.

### 7\. Types of data

Reference Data must distinguish different categories of information rather than treating everything as interchangeable.

| Data category              | Example                         | Reference Data responsibility     |
| -------------------------- | ------------------------------- | --------------------------------- |
| Reference data             | Currency codes                  | Dataset lifecycle                 |
| Classification data        | Industry codes                  | Versioned distribution            |
| Regulatory reference data  | Published tax schedules         | Approved dataset management       |
| Linguistic resources       | Language and locale definitions | Resource distribution             |
| Statistical reference data | Mortality tables                | Dataset versioning                |
| Market observations        | Exchange-rate observations      | Dataset release references        |
| Master data                | Customers and suppliers         | Remains with owning domains       |
| Transactional data         | Journal entries                 | Remains with Ledger Core          |
| Operational data           | Vehicle trips                   | Remains with owning domains       |
| Analytical results         | Risk assessments                | Remains with analytical domains   |
| Personal data              | Identity records                | Remains with identity authorities |

Reference Data shall not become a general-purpose data warehouse or a replacement for the proposed `domains/data/` crate.

### PART III — RESPONSIBILITY BOUNDARIES

### 8\. Common foundation authority matrix

| Common foundation     | Owns semantic responsibility                   | Reference Data provides            |
| --------------------- | ---------------------------------------------- | ---------------------------------- |
| Currency              | Currency identity and monetary conventions     | Currency dataset releases          |
| Jurisdiction          | Legal and territorial relationships            | Jurisdiction datasets              |
| Calendar              | Date and calendar interpretation               | Holiday and calendar resources     |
| Internationalisation  | Linguistic interpretation and formatting       | Locale and language resources      |
| Classification        | Classification semantics                       | Versioned classification schemes   |
| Standards             | Standard identity and applicability vocabulary | Standards metadata releases        |
| Units                 | Measurement and conversion semantics           | Unit definitions                   |
| Commodities           | Commodity representation                       | Commodity reference datasets       |
| Financial Instruments | Instrument semantics                           | Instrument reference datasets      |
| Market Data           | Observation semantics and normalisation        | Bulk dataset lifecycle             |
| Valuation             | Valuation methodologies                        | Approved reference inputs          |
| Financial Mathematics | Mathematical calculations                      | Reference parameter datasets       |
| Actuarial             | Actuarial methodologies                        | Mortality and demographic tables   |
| Statistics            | Statistical methodologies                      | Published statistical datasets     |
| Economic Events       | Economic event semantics                       | Historical event datasets          |
| Contracts             | Shared contract vocabulary                     | Reference resources and code lists |

### 9\. Platform and domain authority matrix

| Component        | Responsibility retained by component                |
| ---------------- | --------------------------------------------------- |
| Ledger Core      | Posting, balancing and financial integrity          |
| Ledger Services  | Ledger reading and reconciliation                   |
| Accounting       | Recognition, measurement and accounting treatment   |
| Taxation         | Tax calculation and applicability                   |
| Payroll          | Compensation and statutory deductions               |
| Compliance       | Regulatory compliance assessment                    |
| Data             | Data governance, lineage and domain data management |
| Security         | Trust, cryptographic verification and enforcement   |
| Identity         | Authentication and identity                         |
| Tenancy          | Organisation and Book ownership                     |
| Books            | Book lifecycle and configuration                    |
| Capabilities     | Operational capability discovery and eligibility    |
| Integrations     | External connectivity and provider communication    |
| Runtime          | Scheduling, resource allocation and execution       |
| Offline Sync     | Replication and synchronisation                     |
| Cache            | Reconstructable caching infrastructure              |
| Events           | Event publication and delivery                      |
| Database adapter | Durable storage and transactions                    |
| Documents        | Document lifecycle and storage                      |
| Admin            | Administrative workflows                            |
| Audit            | Independent audit responsibilities                  |

Reference Data shall own the lifecycle of reference datasets, not the financial meaning of their contents.

### PART IV — COMPLETE PROPOSED DIRECTORY STRUCTURE

### 10\. Master directory

```text
rust/crates/platform/reference-data/
├── Cargo.toml
├── README.md
├── AGENTS.md
├── REFERENCE-DATA-DESIGN.md
├── REFERENCE-DATA-CONTRACT.md
├── RESPONSIBILITY-BOUNDARIES.md
├── AUTHORITY-MATRIX.md
├── DEPENDENCY-POLICY.md
├── DATASET-MODEL.md
├── SOURCE-POLICY.md
├── LICENSING-POLICY.md
├── PROVENANCE-POLICY.md
├── VERSIONING-POLICY.md
├── TEMPORAL-POLICY.md
├── QUALITY-POLICY.md
├── DISTRIBUTION-POLICY.md
├── RETENTION-POLICY.md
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
│   ├── datasets/
│   ├── records/
│   ├── schemas/
│   ├── registry/
│   ├── catalogue/
│   ├── sources/
│   ├── providers/
│   ├── acquisition/
│   ├── ingestion/
│   ├── normalisation/
│   ├── validation/
│   ├── quality/
│   ├── provenance/
│   ├── licensing/
│   ├── trust/
│   ├── versioning/
│   ├── temporal/
│   ├── history/
│   ├── snapshots/
│   ├── resolution/
│   ├── mappings/
│   ├── relationships/
│   ├── governance/
│   ├── stewardship/
│   ├── scope/
│   ├── overrides/
│   ├── lifecycle/
│   ├── activation/
│   ├── packages/
│   ├── distribution/
│   ├── updates/
│   ├── compatibility/
│   ├── migration/
│   ├── offline/
│   ├── synchronisation/
│   ├── distributed/
│   ├── federation/
│   ├── concurrency/
│   ├── resilience/
│   ├── persistence/
│   ├── indexing/
│   ├── query/
│   ├── retention/
│   ├── recovery/
│   ├── interoperability/
│   ├── events/
│   ├── administration/
│   ├── security/
│   ├── privacy/
│   ├── diagnostics/
│   ├── performance/
│   └── verification/
│
├── schemas/
├── data/
├── fixtures/
├── tests/
├── benches/
├── examples/
├── verification/
├── evidence/
└── docs/
```

This is the proposed target architecture. Related modules may initially be combined where doing so improves maintainability. They shall be separated as their implemented responsibilities justify it.

Empty directories and placeholder implementations shall not count as progress toward production readiness.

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
├── resource_limits.rs
├── metadata.rs
├── traits.rs
└── contracts/
    ├── mod.rs
    ├── dataset.rs
    ├── record.rs
    ├── schema.rs
    ├── provider.rs
    ├── source.rs
    ├── validation.rs
    ├── snapshot.rs
    ├── resolution.rs
    ├── distribution.rs
    └── persistence.rs
```

### 12\. Fundamental types

| Proposed type          | Responsibility                            |
| ---------------------- | ----------------------------------------- |
| DatasetId              | Stable dataset identity                   |
| DatasetVersion         | Immutable dataset release identity        |
| DatasetDescriptor      | Dataset metadata                          |
| DatasetManifest        | Release contents and integrity references |
| ReferenceRecordId      | Stable record identity                    |
| ReferenceRecordVersion | Specific record revision                  |
| SourceId               | Identifies originating source             |
| ProviderId             | Identifies delivery provider              |
| SchemaReference        | Identifies applicable schema              |
| DatasetSnapshot        | Immutable view of dataset releases        |
| ReferenceContext       | Context for reference resolution          |
| ReferenceEvidence      | Provenance and resolution evidence        |
| EffectivePeriod        | Real-world validity interval              |
| KnowledgePeriod        | Period during which information was known |
| QualityAssessment      | Dataset validation results                |
| ActivationPlan         | Proposed dataset activation               |
| DistributionManifest   | Package distribution metadata             |
| DatasetRevision        | Registry concurrency revision             |

Existing common identifiers, date types, exact decimal types and hashing interfaces shall be reused wherever applicable.

### PART VI — UNIVERSAL DATASET MODEL

### 13\. Dataset directory

```text
src/datasets/
├── mod.rs
├── dataset.rs
├── descriptor.rs
├── manifest.rs
├── classification.rs
├── ownership.rs
├── contents.rs
├── coverage.rs
├── completeness.rs
├── dependencies.rs
├── compatibility.rs
├── lifecycle.rs
├── provenance.rs
├── requirements.rs
└── kinds/
    ├── mod.rs
    ├── reference.rs
    ├── classification.rs
    ├── regulatory.rs
    ├── linguistic.rs
    ├── statistical.rs
    ├── historical.rs
    └── extensible.rs
```

### 14\. Dataset categories

Vimbai shall support extensible dataset categories rather than a permanently fixed enumeration of all worldwide information.

| Category       | Potential datasets                              |
| -------------- | ----------------------------------------------- |
| Monetary       | Currency definitions, historical currency codes |
| Geographic     | Countries, territories, subdivisions            |
| Jurisdictional | Legal jurisdictions, regulatory authorities     |
| Linguistic     | Languages, scripts, locale resources            |
| Temporal       | Calendars, holidays, time-zone releases         |
| Industrial     | Industry classifications                        |
| Commercial     | Product and service classification schemes      |
| Measurement    | Units and measurement definitions               |
| Financial      | Financial instrument identifiers                |
| Commodity      | Commodity classifications                       |
| Accounting     | Standards metadata and framework references     |
| Taxation       | Published statutory schedules                   |
| Payroll        | Published contribution and deduction parameters |
| Actuarial      | Mortality and morbidity tables                  |
| Economic       | Published inflation and economic indicators     |
| Environmental  | Emission-factor datasets                        |
| Transport      | Location codes and transport classifications    |
| Historical     | Superseded reference datasets                   |

These are supported dataset categories, not a claim that all such datasets are currently installed or implemented.

### 15\. Dataset descriptor

An illustrative proposed manifest:

```json
{
  "schema_version": "1.0",
  "dataset_id": "currency.iso4217",
  "release_id": "example-release-001",
  "semantic_owner": "common.currency",
  "source_ref": "approved-source",
  "schema_ref": "currency-reference-v1",
  "coverage": {
    "scope": "international"
  },
  "dependencies": [],
  "licence_ref": "verified-licence-record",
  "content_digest": "sha256:<computed-digest>",
  "provenance_ref": "source-evidence-record"
}
```

The manifest must not claim authoritative status merely because it contains the name of an international standards organisation.

Source authenticity, integrity and licensing must be independently established.

### PART VII — RECORD AND SCHEMA INFRASTRUCTURE

### 16\. Records directory

```text
src/records/
├── mod.rs
├── record.rs
├── envelope.rs
├── identity.rs
├── revision.rs
├── effective_period.rs
├── source_reference.rs
├── status.rs
├── aliases.rs
├── relationships.rs
├── supersession.rs
├── correction.rs
└── validation.rs
```

### 17\. Schemas directory

```text
src/schemas/
├── mod.rs
├── schema_reference.rs
├── schema_registry.rs
├── schema_version.rs
├── schema_resolution.rs
├── compatibility.rs
├── validation_contract.rs
├── owner_binding.rs
├── schema_dependencies.rs
└── evolution/
    ├── mod.rs
    ├── additive_changes.rs
    ├── breaking_changes.rs
    ├── migration_contract.rs
    └── compatibility_report.rs
```

### 18\. Semantic schema ownership

The Reference Data crate shall own generic dataset envelopes, manifests and release metadata.

Specialist components shall own their semantic record schemas.

For example:

| Schema                      | Owner                 |
| --------------------------- | --------------------- |
| Dataset manifest            | Reference Data        |
| Currency record             | Currency              |
| Jurisdiction record         | Jurisdiction          |
| Holiday definition          | Calendar              |
| Locale definition           | Internationalisation  |
| Financial instrument record | Financial Instruments |
| Mortality table             | Actuarial             |
| Tax parameter semantics     | Taxation              |
| Emission factor semantics   | Environmental domain  |

This separation prevents Reference Data from becoming a monolithic implementation of every financial and regulatory concept.

### PART VIII — REGISTRY AND CATALOGUE

### 19\. Registry directory

```text
src/registry/
├── mod.rs
├── registry.rs
├── registration.rs
├── release_registration.rs
├── lookup.rs
├── enumeration.rs
├── revisions.rs
├── ownership.rs
├── aliases.rs
├── conflicts.rs
├── retirement.rs
└── validation/
    ├── mod.rs
    ├── duplicate_identity.rs
    ├── release_integrity.rs
    ├── ownership.rs
    └── dependencies.rs
```

### 20\. Dataset catalogue directory

```text
src/catalogue/
├── mod.rs
├── catalogue.rs
├── dataset_summary.rs
├── release_summary.rs
├── source_summary.rs
├── coverage_summary.rs
├── availability.rs
├── discovery.rs
├── filters.rs
├── pagination.rs
└── compatibility.rs
```

The dataset catalogue shall describe available reference datasets.

It shall not duplicate the existing repository service catalogue or the Capabilities registry.

| Registry                   | Purpose                         |
| -------------------------- | ------------------------------- |
| Existing service catalogue | Service identity and ownership  |
| Capabilities registry      | Operational functionality       |
| Reference Data registry    | Dataset identities and releases |

### PART IX — SOURCES AND PROVIDERS

### 21\. Sources directory

```text
src/sources/
├── mod.rs
├── source.rs
├── identity.rs
├── authority.rs
├── registration.rs
├── ownership.rs
├── jurisdiction.rs
├── coverage.rs
├── publication_policy.rs
├── authenticity.rs
├── source_priority.rs
├── revocation.rs
└── validation.rs
```

### 22\. Providers directory

```text
src/providers/
├── mod.rs
├── provider.rs
├── descriptor.rs
├── registration.rs
├── binding.rs
├── availability.rs
├── delivery_contract.rs
├── compatibility.rs
├── provider_selection.rs
├── local/
│   ├── mod.rs
│   ├── embedded.rs
│   ├── filesystem_reference.rs
│   └── imported_package.rs
├── remote/
│   ├── mod.rs
│   ├── endpoint_reference.rs
│   ├── release_discovery.rs
│   └── delivery_evidence.rs
└── manual/
    ├── mod.rs
    ├── submission.rs
    ├── supporting_evidence.rs
    └── review_contract.rs
```

### 23\. Potential reference-data sources

| Information                   | Potential source                                         |
| ----------------------------- | -------------------------------------------------------- |
| Currency codes                | ISO 4217 maintenance authority                           |
| Country codes                 | ISO 3166                                                 |
| Language identifiers          | IANA language subtag registry                            |
| Locale resources              | Unicode CLDR                                             |
| Time zones                    | IANA Time Zone Database                                  |
| Industry classifications      | United Nations ISIC and national schemes                 |
| Product classifications       | United Nations CPC and applicable national schemes       |
| Trade classifications         | WCO Harmonized System                                    |
| Legal entity identifiers      | GLEIF                                                    |
| Measurement definitions       | BIPM and applicable standards bodies                     |
| Economic statistics           | National statistical agencies, IMF, World Bank           |
| Exchange-rate publications    | Central banks and approved providers                     |
| Tax parameters                | National and regional revenue authorities                |
| Accounting standards metadata | IFRS Foundation, IPSASB and national standard setters    |
| Actuarial datasets            | Statistical agencies and approved actuarial institutions |

These are candidate sources. Their access conditions, redistribution rights, coverage and reliability must be verified before integration.

Some standards and datasets are copyrighted, licensed or commercially restricted. Vimbai shall not assume that public accessibility grants unrestricted redistribution rights.

### PART X — ACQUISITION AND INGESTION

### 24\. Acquisition directory

```text
src/acquisition/
├── mod.rs
├── request.rs
├── acquisition_plan.rs
├── source_selection.rs
├── release_discovery.rs
├── download_contract.rs
├── manual_import.rs
├── scheduled_refresh.rs
├── incremental_acquisition.rs
├── checksum_evidence.rs
├── retry_policy.rs
└── result.rs
```

### 25\. Ingestion directory

```text
src/ingestion/
├── mod.rs
├── ingestion_request.rs
├── ingestion_plan.rs
├── staging.rs
├── pipeline.rs
├── batch.rs
├── streaming.rs
├── checkpoint.rs
├── deduplication.rs
├── idempotency.rs
├── rejection.rs
├── quarantine.rs
├── reconciliation.rs
└── formats/
    ├── mod.rs
    ├── csv_contract.rs
    ├── json_contract.rs
    ├── xml_contract.rs
    ├── spreadsheet_contract.rs
    ├── archive_contract.rs
    └── extensible_format.rs
```

### 26\. Dataset ingestion pipeline

01

Discover approved source release

02

Acquire source artifact

03

Verify integrity and provenance

04

Validate licence and redistribution rights

05

Stage and parse records

06

Invoke semantic owner validation

07

Evaluate completeness and quality

08

Resolve conflicts and dependencies

09

Obtain required approval

10

Register immutable dataset release

11

Activate approved release

12

Distribute and verify installed snapshots

External communication shall use approved integration and adapter infrastructure.

Runtime shall schedule acquisition jobs. Reference Data shall not implement another general-purpose scheduler or network transport engine.

### PART XI — NORMALISATION AND DATA QUALITY

### 27\. Normalisation directory

```text
src/normalisation/
├── mod.rs
├── pipeline.rs
├── encoding.rs
├── field_mapping.rs
├── canonical_envelope.rs
├── missing_values.rs
├── source_identifiers.rs
├── duplicate_records.rs
├── owner_normalisation.rs
└── transformation_evidence.rs
```

Generic structural normalisation may occur within Reference Data.

Semantic normalisation shall be delegated to the relevant owner.

For example, Reference Data must not independently determine currency equivalence, unit conversions or jurisdictional relationships.

### 28\. Quality directory

```text
src/quality/
├── mod.rs
├── assessment.rs
├── quality_policy.rs
├── dimensions.rs
├── completeness.rs
├── consistency.rs
├── uniqueness.rs
├── timeliness.rs
├── validity.rs
├── coverage.rs
├── anomalies.rs
├── reconciliation.rs
├── thresholds.rs
├── exceptions.rs
└── quality_report.rs
```

### 29\. Quality dimensions

Accuracy

Agreement with approved source evidence.

Completeness

Required records and fields are present.

Consistency

No unexplained contradictions.

Timeliness

Publication and validity dates are understood.

Uniqueness

No conflicting duplicate identities.

Traceability

Every release has identifiable provenance.

Coverage

Supported and unsupported regions are explicit.

Integrity

Content matches verified release evidence.

A dataset must not be described as worldwide merely because it contains many countries.

Coverage must be measured and explicitly reported.

### PART XII — PROVENANCE, LICENSING AND TRUST

### 30\. Provenance directory

```text
src/provenance/
├── mod.rs
├── provenance.rs
├── source_artifact.rs
├── publication_reference.rs
├── acquisition_evidence.rs
├── transformation_evidence.rs
├── validation_evidence.rs
├── approval_evidence.rs
├── release_evidence.rs
├── content_digest.rs
├── lineage.rs
└── verification.rs
```

### 31\. Licensing directory

```text
src/licensing/
├── mod.rs
├── licence_reference.rs
├── licence_record.rs
├── usage_rights.rs
├── redistribution_rights.rs
├── modification_rights.rs
├── attribution.rs
├── territorial_restrictions.rs
├── commercial_restrictions.rs
├── expiry.rs
├── compatibility.rs
└── assessment.rs
```

### 32\. Trust directory

```text
src/trust/
├── mod.rs
├── source_trust.rs
├── provider_trust.rs
├── trust_evidence.rs
├── integrity_evidence.rs
├── signature_reference.rs
├── issuer_reference.rs
├── revocation.rs
├── freshness.rs
└── verification_contract.rs
```

The existing security and cryptographic authorities shall perform applicable cryptographic verification.

Reference Data shall consume the resulting evidence.

A SHA-256 checksum establishes content integrity relative to an expected digest. It does not, by itself, establish that the publisher is trustworthy or that the information is factually correct.

### PART XIII — TEMPORAL AND HISTORICAL INFRASTRUCTURE

### 33\. Versioning directory

```text
src/versioning/
├── mod.rs
├── dataset_version.rs
├── record_version.rs
├── schema_version.rs
├── release_identifier.rs
├── source_version.rs
├── supersession.rs
├── correction.rs
├── compatibility.rs
├── release_history.rs
└── version_resolution.rs
```

### 34\. Temporal directory

```text
src/temporal/
├── mod.rs
├── effective_period.rs
├── knowledge_period.rs
├── publication_time.rs
├── acquisition_time.rs
├── activation_time.rs
├── expiry.rs
├── future_effective.rs
├── retrospective_change.rs
├── interval_validation.rs
└── bitemporal/
    ├── mod.rs
    ├── query.rs
    ├── selection.rs
    ├── correction.rs
    └── consistency.rs
```

### 35\. Bitemporal reference data

Reference Data shall distinguish when information applies in the real world from when Vimbai became aware of it.

### Illustrative retrospective regulatory update

A correction published on March 1 may have legal effect from January 1. Both dates must be preserved.

### 36\. Interactive temporal-resolution example

### Historical dataset resolution

Hypothetical statutory parameter, not an actual tax rate.

Effective date02/01/27

Known as of02/15/27

Resolved illustrative parameter

### 10%

Original release, before the retrospective correction became known.

This infrastructure is necessary for reproducing historical calculations, audit evidence and regulatory assessments.

A newly published dataset must not silently alter previously posted financial transactions.

### 37\. History directory

```text
src/history/
├── mod.rs
├── historical_record.rs
├── historical_release.rs
├── release_lineage.rs
├── change_history.rs
├── corrections.rs
├── withdrawals.rs
├── historical_resolution.rs
└── reproducibility.rs
```

### PART XIV — IMMUTABLE SNAPSHOTS

### 38\. Snapshots directory

```text
src/snapshots/
├── mod.rs
├── snapshot.rs
├── snapshot_id.rs
├── snapshot_manifest.rs
├── dataset_binding.rs
├── dependency_binding.rs
├── consistency.rs
├── creation.rs
├── pinning.rs
├── comparison.rs
├── verification.rs
└── release.rs
```

### 39\. Snapshot guarantees

A snapshot shall identify the exact compatible dataset releases supplied to a consumer.

For example:

```text
Reference snapshot
├── Currency release A
├── Jurisdiction release B
├── Calendar release C
├── Classification release D
├── Tax parameter release E
└── Locale release F
```

A financial operation shall not read one dataset version at the beginning and an incompatible replacement halfway through processing.

The operation shall receive an appropriate immutable snapshot or typed reference-data inputs.

The owning financial component shall preserve the necessary evidence of those inputs under its existing contracts.

### PART XV — REFERENCE RESOLUTION

### 40\. Resolution directory

```text
src/resolution/
├── mod.rs
├── resolver.rs
├── request.rs
├── context.rs
├── result.rs
├── reason.rs
├── precedence.rs
├── source_selection.rs
├── version_selection.rs
├── temporal_selection.rs
├── scope_selection.rs
├── compatibility.rs
├── freshness.rs
├── conflict_resolution.rs
├── fallback_policy.rs
└── evidence.rs
```

### 41\. Resolution outcomes

| Outcome        | Meaning                                 |
| -------------- | --------------------------------------- |
| Resolved       | Applicable verified record found        |
| Not found      | Requested record absent                 |
| Unsupported    | Dataset coverage unavailable            |
| Not applicable | Record does not apply to context        |
| Ambiguous      | Multiple unresolved candidates          |
| Conflicting    | Sources disagree materially             |
| Stale          | Freshness requirement unsatisfied       |
| Unverified     | Required trust evidence unavailable     |
| Restricted     | Usage or access restriction applies     |
| Incompatible   | Dataset cannot satisfy required schema  |
| Indeterminate  | Resolution cannot safely be established |

Unknown data must not silently become zero, false, a default country, a default currency or a default statutory rate.

### 42\. Resolution context

The resolution request may contain references to the applicable Book, organisation, jurisdiction, effective date, knowledge date, requested schema, source policy and pinned dataset snapshot.

The context shall be immutable for the duration of a resolution operation.

Jurisdiction applicability itself remains with the relevant legal and financial authorities.

### PART XVI — MAPPINGS AND RELATIONSHIPS

### 43\. Mappings directory

```text
src/mappings/
├── mod.rs
├── mapping.rs
├── mapping_set.rs
├── source_reference.rs
├── target_reference.rs
├── mapping_version.rs
├── mapping_provenance.rs
├── equivalence_evidence.rs
├── partial_mapping.rs
├── ambiguity.rs
├── supersession.rs
└── validation.rs
```

### 44\. Relationships directory

```text
src/relationships/
├── mod.rs
├── relationship.rs
├── relationship_set.rs
├── relationship_version.rs
├── dependency_reference.rs
├── parent_reference.rs
├── successor_reference.rs
├── external_reference.rs
├── effective_period.rs
└── validation.rs
```

Reference Data may manage versioned crosswalk datasets.

For example, a national industry classification may be mapped to an international classification.

However, Classification shall own the meaning of equivalence, hierarchy and classification relationships. Reference Data shall preserve and distribute the approved mappings.

### PART XVII — GOVERNANCE AND STEWARDSHIP

### 45\. Governance directory

```text
src/governance/
├── mod.rs
├── governance_policy.rs
├── dataset_ownership.rs
├── source_approval.rs
├── release_approval.rs
├── change_request.rs
├── review_contract.rs
├── exception_request.rs
├── segregation_of_duties.rs
├── approval_evidence.rs
└── policy_resolution.rs
```

### 46\. Stewardship directory

```text
src/stewardship/
├── mod.rs
├── steward_reference.rs
├── dataset_assignment.rs
├── quality_issue.rs
├── correction_request.rs
├── dispute.rs
├── review_status.rs
├── remediation.rs
└── resolution_evidence.rs
```

Dataset stewards shall be assigned through existing identity and administrative authorities.

Reference Data must not create its own user accounts, roles or permission engine.

Critical regulatory and financial reference-data changes should require independent review according to applicable risk policies.

### PART XVIII — SCOPE AND ORGANISATION OVERRIDES

### 47\. Scope directory

```text
src/scope/
├── mod.rs
├── scope.rs
├── global.rs
├── deployment.rs
├── jurisdiction.rs
├── organisation.rs
├── book.rs
├── private.rs
├── visibility.rs
└── isolation.rs
```

### 48\. Overrides directory

```text
src/overrides/
├── mod.rs
├── override_record.rs
├── override_policy.rs
├── scope_binding.rs
├── source_reference.rs
├── justification.rs
├── approval_reference.rs
├── effective_period.rs
├── precedence.rs
├── conflict_detection.rs
├── expiry.rs
├── revocation.rs
└── verification.rs
```

### 49\. Scoped data architecture

Global reference datasets

Shared international reference information

Jurisdiction-specific datasets

Applicable national and regional information

Deployment datasets

Approved self-hosted or managed resources

Organisation datasets

Private organisation-specific references

Book-specific configuration

Approved selection and applicable overrides

This represents possible scopes, not a universal rule that narrower data automatically overrides authoritative law or international standards.

An organisation may maintain private industry codes or internal reference values.

It must not silently redefine official currency precision, statutory requirements or authoritative external datasets.

### PART XIX — DATASET LIFECYCLE

### 50\. Lifecycle directory

```text
src/lifecycle/
├── mod.rs
├── state.rs
├── transition.rs
├── discovery.rs
├── staging.rs
├── validation.rs
├── approval.rs
├── registration.rs
├── activation.rs
├── suspension.rs
├── quarantine.rs
├── supersession.rs
├── withdrawal.rs
├── retirement.rs
└── reconciliation.rs
```

### 51\. Dataset lifecycle states

Discovered

Acquired

Staged

Validated

Approved

Registered

Active

Superseded

Retained or archived

Rejected, quarantined, suspended and withdrawn states are also supported through validated transitions.

Installation, validation, approval and activation must remain distinct.

A downloaded dataset is not automatically an approved dataset.

### PART XX — ACTIVATION AND ATOMIC UPDATES

### 52\. Activation directory

```text
src/activation/
├── mod.rs
├── activation_request.rs
├── activation_plan.rs
├── dependency_check.rs
├── compatibility_check.rs
├── quality_check.rs
├── approval_reference.rs
├── impact_assessment.rs
├── snapshot_preparation.rs
├── commit_contract.rs
├── activation_result.rs
├── reconciliation.rs
└── rollback_plan.rs
```

### 53\. Atomic activation requirements

Dataset updates shall follow a prepare, validate and commit process.

The currently active dataset snapshot shall remain available until the replacement has passed all mandatory checks.

The existing database adapter shall provide durable transactional activation where applicable.

If multiple independent systems participate in activation, application orchestration shall manage the operation and its recovery. Reference Data must not falsely claim atomicity across unrelated distributed systems.

### PART XXI — UNIVERSAL REFERENCE DATA PACKAGES

### 54\. Packages directory

```text
src/packages/
├── mod.rs
├── package_id.rs
├── package_manifest.rs
├── contents.rs
├── dependencies.rs
├── compatibility.rs
├── provenance.rs
├── licence_manifest.rs
├── integrity_manifest.rs
├── installation/
│   ├── mod.rs
│   ├── request.rs
│   ├── plan.rs
│   ├── staging.rs
│   ├── validation.rs
│   └── reconciliation.rs
├── export/
│   ├── mod.rs
│   ├── selection.rs
│   ├── manifest_generation.rs
│   └── verification.rs
└── removal/
    ├── mod.rs
    ├── dependency_check.rs
    ├── retention_check.rs
    └── removal_plan.rs
```

### 55\. Worldwide data packs

Vimbai should support independently installable data packages.

| Pack              | Contents                                        |
| ----------------- | ----------------------------------------------- |
| Global core pack  | Essential international reference datasets      |
| Currency pack     | Approved currency definitions and history       |
| Jurisdiction pack | Applicable legal and territorial reference data |
| Language pack     | Approved linguistic resources                   |
| Calendar pack     | Calendar, holiday and time-zone resources       |
| Industry pack     | Relevant classification datasets                |
| Regulatory pack   | Approved regulatory reference parameters        |
| Actuarial pack    | Approved demographic and actuarial tables       |
| Historical pack   | Archived reference-data releases                |
| Organisation pack | Private organisation reference datasets         |

### 56\. Relationship with Capabilities

The existing `CAPABILITIES-DESIGN.md` already proposes capability packs.

The two architectures must not compete.

| Capability pack                     | Reference-data package                   |
| ----------------------------------- | ---------------------------------------- |
| Describes available functionality   | Contains or references approved datasets |
| Managed by Capabilities             | Managed by Reference Data                |
| Declares required data dependencies | Satisfies verified dataset dependencies  |
| Resolves operational eligibility    | Resolves installed dataset versions      |

A capability pack may reference a required reference-data package.

It shall not independently maintain another dataset registry.

### PART XXII — DISTRIBUTION AND UPDATES

### 57\. Distribution directory

```text
src/distribution/
├── mod.rs
├── distribution_manifest.rs
├── release_channel.rs
├── distribution_plan.rs
├── package_selection.rs
├── dependency_selection.rs
├── delivery_contract.rs
├── bandwidth_policy.rs
├── regional_availability.rs
├── licensing_constraints.rs
├── offline_export.rs
└── verification.rs
```

### 58\. Updates directory

```text
src/updates/
├── mod.rs
├── update_discovery.rs
├── update_request.rs
├── update_plan.rs
├── release_comparison.rs
├── incremental_update.rs
├── full_update.rs
├── dependency_resolution.rs
├── staged_update.rs
├── activation_contract.rs
├── rollback_plan.rs
└── reconciliation.rs
```

### 59\. Update strategies

| Strategy                     | Appropriate environment                 |
| ---------------------------- | --------------------------------------- |
| Embedded bootstrap dataset   | Initial offline installation            |
| Full dataset replacement     | Small or substantially changed datasets |
| Incremental update           | Large datasets with limited changes     |
| Selective regional update    | Jurisdiction-specific installations     |
| Scheduled refresh            | Connected deployments                   |
| Manual import                | Offline and sovereign deployments       |
| Peer distribution            | Approved federated environments         |
| Historical package retrieval | Audit and historical reconstruction     |

Updates must not require every Vimbai installation to download the complete worldwide dataset collection.

### PART XXIII — WORLDWIDE OFFLINE OPERATION

### 60\. Offline directory

```text
src/offline/
├── mod.rs
├── offline_profile.rs
├── bootstrap_snapshot.rs
├── local_dataset_registry.rs
├── installed_releases.rs
├── offline_resolution.rs
├── freshness_policy.rs
├── stale_data.rs
├── deferred_updates.rs
├── package_import.rs
├── package_export.rs
├── reconnect_reconciliation.rs
└── recovery.rs
```

### 61\. Offline operating requirements

Vimbai must remain capable of performing supported local operations without an internet connection.

This includes installations in rural communities, remote farms, mines, ships, isolated facilities, regions with unreliable connectivity and air-gapped institutions.

| Situation                           | Required behaviour                                |
| ----------------------------------- | ------------------------------------------------- |
| Installed verified dataset          | Resolve locally                                   |
| Internet unavailable                | Continue supported local operations               |
| Dataset freshness exceeded          | Apply explicit freshness policy                   |
| Required statutory data unavailable | Report limitation                                 |
| New release discovered              | Stage update without disrupting active operations |
| Update interrupted                  | Preserve previous valid snapshot                  |
| Historical dataset requested        | Resolve retained release where available          |
| Restricted remote dataset           | Never silently transmit private data              |

### 62\. Freshness policies

Different datasets have different freshness requirements.

Currency definitions, market observations, tax parameters, historical mortality tables and language resources cannot all share one arbitrary expiry period.

Freshness shall be defined by the applicable dataset and semantic owner.

An old historical dataset may remain perfectly valid for historical reconstruction, even when unsuitable for a new current-period calculation.

### PART XXIV — SYNCHRONISATION AND DISTRIBUTED OPERATION

### 63\. Synchronisation directory

```text
src/synchronisation/
├── mod.rs
├── synchronisation_manifest.rs
├── release_inventory.rs
├── version_comparison.rs
├── missing_releases.rs
├── delta_reference.rs
├── conflict_classification.rs
├── transfer_contract.rs
├── reconciliation.rs
└── verification.rs
```

The existing Offline Sync component shall retain responsibility for replication infrastructure.

Reference Data shall define dataset-specific reconciliation semantics.

### 64\. Distributed directory

```text
src/distributed/
├── mod.rs
├── node_inventory.rs
├── release_advertisement.rs
├── snapshot_availability.rs
├── replica_reference.rs
├── distribution_constraints.rs
├── consistency_requirements.rs
├── partition_awareness.rs
├── reconciliation.rs
└── verification.rs
```

### 65\. Federation directory

```text
src/federation/
├── mod.rs
├── peer_reference.rs
├── dataset_advertisement.rs
├── trust_evidence.rs
├── release_exchange.rs
├── sovereignty_constraints.rs
├── licensing_constraints.rs
├── compatibility.rs
├── revocation.rs
└── reconciliation.rs
```

### 66\. Distributed reference-data architecture

### Approved dataset release

Versioned manifest and verified content

Offline device

Independent installed snapshot

Self-hosted organisation

Independent installed snapshot

Regional deployment

Independent installed snapshot

Federated institution

Independent installed snapshot

Different deployments may legitimately use different dataset versions.

Consistency requirements shall depend on the operation.

Cross-node financial operations that require identical reference inputs must explicitly establish compatible snapshot references.

Reference Data shall not introduce another distributed consensus engine.

### PART XXV — CONCURRENCY

### 67\. Concurrency directory

```text
src/concurrency/
├── mod.rs
├── immutable_snapshots.rs
├── registry_revision.rs
├── optimistic_updates.rs
├── compare_and_swap.rs
├── concurrent_ingestion.rs
├── concurrent_activation.rs
├── reader_isolation.rs
├── update_conflicts.rs
├── fencing_reference.rs
└── reconciliation.rs
```

### 68\. Concurrent reader and writer guarantees

Existing operations retain their pinned inputs while newly admitted operations may use the activated release.

Concurrent ingestion must not expose partially imported records.

Concurrent activation must not produce inconsistent dataset combinations.

The actual locking, transactions and durability mechanisms shall remain with the existing persistence and runtime authorities.

### PART XXVI — RESILIENCE AND RECOVERY

### 69\. Resilience directory

```text
src/resilience/
├── mod.rs
├── failure_classification.rs
├── source_failure.rs
├── provider_failure.rs
├── invalid_release.rs
├── interrupted_ingestion.rs
├── interrupted_activation.rs
├── corrupted_package.rs
├── degraded_resolution.rs
├── fallback_snapshot.rs
├── quarantine.rs
└── reconciliation.rs
```

### 70\. Recovery directory

```text
src/recovery/
├── mod.rs
├── recovery_plan.rs
├── registry_reconstruction.rs
├── snapshot_reconstruction.rs
├── release_recovery.rs
├── package_recovery.rs
├── activation_recovery.rs
├── backup_reference.rs
├── restore_contract.rs
└── verification.rs
```

### 71\. Failure isolation

| Failure                               | Required response                     |
| ------------------------------------- | ------------------------------------- |
| Source unavailable                    | Preserve existing approved datasets   |
| Provider compromised                  | Quarantine affected releases          |
| Dataset malformed                     | Reject activation                     |
| Update interrupted                    | Recover consistent prior state        |
| Dataset corrupted                     | Restore verified copy                 |
| Source withdrawn                      | Apply revocation and retention policy |
| Network partition                     | Continue permitted local resolution   |
| Storage exhausted                     | Stop unsafe ingestion                 |
| Dependency unavailable                | Block affected activation             |
| Organisation-specific dataset failure | Isolate affected organisation         |
| Invalid historical correction         | Preserve previous approved evidence   |

A failure in an optional statistical dataset must not bring down Vimbai's core accounting functionality.

### PART XXVII — PERSISTENCE, INDEXING AND QUERY

### 72\. Persistence directory

```text
src/persistence/
├── mod.rs
├── contracts.rs
├── dataset_repository.rs
├── release_repository.rs
├── record_repository.rs
├── source_repository.rs
├── provenance_repository.rs
├── snapshot_repository.rs
├── lifecycle_repository.rs
├── activation_repository.rs
├── retention_repository.rs
└── transaction_contract.rs
```

### 73\. Indexing directory

```text
src/indexing/
├── mod.rs
├── index_descriptor.rs
├── identity_index.rs
├── version_index.rs
├── temporal_index.rs
├── source_index.rs
├── scope_index.rs
├── alias_index.rs
├── relationship_index.rs
├── index_reconstruction.rs
└── consistency.rs
```

### 74\. Query directory

```text
src/query/
├── mod.rs
├── request.rs
├── filters.rs
├── projection.rs
├── pagination.rs
├── sorting.rs
├── temporal_query.rs
├── historical_query.rs
├── batch_query.rs
├── streaming_query.rs
├── scope_filter.rs
└── result.rs
```

Reference Data shall own logical dataset storage contracts.

SQLite, PostgreSQL and other supported persistence implementations shall remain within the database adapter.

There shall be no second database engine, independent transaction manager or competing storage abstraction without an approved architectural reason.

### PART XXVIII — RETENTION AND HISTORICAL PRESERVATION

### 75\. Retention directory

```text
src/retention/
├── mod.rs
├── retention_policy.rs
├── historical_requirements.rs
├── legal_hold_reference.rs
├── snapshot_dependencies.rs
├── archive_plan.rs
├── archive_manifest.rs
├── deletion_eligibility.rs
├── restricted_content.rs
├── disposal_contract.rs
└── verification.rs
```

### 76\. Retention requirements

Reference datasets shall not be deleted merely because a newer release exists.

Historical releases may be necessary to reproduce previous financial calculations, regulatory assessments and audit evidence.

Retention must also respect licensing restrictions, privacy obligations and applicable law.

Where full historical content cannot lawfully be retained, the owning components must establish an approved reproducibility strategy, such as retaining permitted input evidence, source references and calculation parameters.

Reference Data must never delete authoritative ledger records during dataset retirement.

### PART XXIX — INTEROPERABILITY AND MIGRATION

### 77\. Interoperability directory

```text
src/interoperability/
├── mod.rs
├── import_contract.rs
├── export_contract.rs
├── format_descriptor.rs
├── schema_mapping.rs
├── identifier_mapping.rs
├── external_references.rs
├── package_exchange.rs
├── compatibility.rs
└── verification.rs
```

### 78\. Migration directory

```text
src/migration/
├── mod.rs
├── migration_plan.rs
├── legacy_catalogues.rs
├── embedded_datasets.rs
├── identifier_migration.rs
├── schema_migration.rs
├── release_migration.rs
├── historical_preservation.rs
├── compatibility_validation.rs
└── reconciliation.rs
```

### 79\. Existing currency catalogue migration

The current `common/src/iso_currencies.rs` implementation must not be discarded prematurely.

The migration should proceed as follows:

| Stage | Required action                                             |
| ----- | ----------------------------------------------------------- |
| 1     | Inventory every existing currency catalogue consumer        |
| 2     | Establish provenance for the existing compiled records      |
| 3     | Validate records against approved currency sources          |
| 4     | Generate a versioned bootstrap dataset                      |
| 5     | Preserve existing common currency interfaces                |
| 6     | Introduce typed snapshot-based lookup                       |
| 7     | Integrate approved runtime dataset resolution               |
| 8     | Reconcile unknown-currency fallback behaviour               |
| 9     | Verify monetary precision and historical compatibility      |
| 10    | Retire duplicated legacy data only after migration succeeds |

Existing ledger and accounting behaviour must remain correct throughout the migration.

### PART XXX — EVENTS AND ADMINISTRATION

### 80\. Events directory

```text
src/events/
├── mod.rs
├── event_contract.rs
├── dataset_registered.rs
├── release_discovered.rs
├── release_validated.rs
├── release_approved.rs
├── release_activated.rs
├── release_superseded.rs
├── release_withdrawn.rs
├── dataset_quarantined.rs
├── snapshot_changed.rs
├── quality_issue_detected.rs
└── update_available.rs
```

The existing Events crate shall own event delivery and subscription infrastructure.

### 81\. Administration directory

```text
src/administration/
├── mod.rs
├── dataset_inventory.rs
├── source_inventory.rs
├── release_inventory.rs
├── installed_datasets.rs
├── activation_request.rs
├── update_request.rs
├── quarantine_request.rs
├── coverage_report.rs
├── quality_report.rs
├── provenance_report.rs
├── licensing_report.rs
└── verification_report.rs
```

### 82\. Illustrative administration interface

### Reference Data

Illustrative administration view

Installed

### 24

Updates

### 3

Needs review

### 1

Currency definitions

Verified

Jurisdiction reference

Verified

Calendar resources

Update available

Language resources

Verified

Statutory parameters

Review required

Historical datasets

Retained

Example values only. This does not represent current installed Vimbai datasets.

Ordinary users should not need to manage every underlying reference dataset manually.

The application should resolve the appropriate approved resources for the user's Book and operating context.

### PART XXXI — SECURITY AND PRIVACY

### 83\. Security directory

```text
src/security/
├── mod.rs
├── threat_model.rs
├── source_authenticity.rs
├── package_integrity.rs
├── manifest_validation.rs
├── malicious_payload.rs
├── archive_safety.rs
├── parser_safety.rs
├── resource_exhaustion.rs
├── replay_protection.rs
├── downgrade_protection.rs
├── scope_isolation.rs
├── approval_evidence.rs
├── quarantine_contract.rs
└── verification.rs
```

### 84\. Privacy directory

```text
src/privacy/
├── mod.rs
├── data_classification.rs
├── metadata_minimisation.rs
├── private_datasets.rs
├── organisation_isolation.rs
├── sovereignty_constraints.rs
├── disclosure_policy.rs
├── restricted_distribution.rs
├── diagnostics_redaction.rs
└── retention_constraints.rs
```

### 85\. Threat model

| Threat                           | Required protection                               |
| -------------------------------- | ------------------------------------------------- |
| Fake official dataset            | Verified source identity                          |
| Modified currency precision      | Integrity and semantic validation                 |
| Manipulated statutory parameters | Independent approval and provenance               |
| Malicious archive                | Safe extraction and configurable resource budgets |
| Dataset poisoning                | Quality checks and source reconciliation          |
| Forged approval                  | Authoritative approval evidence                   |
| Cross-organisation leakage       | Scope isolation                                   |
| Stale dataset replay             | Version and freshness validation                  |
| Malicious downgrade              | Approved rollback policy                          |
| Unauthorised redistribution      | Licensing enforcement                             |
| Excessive data ingestion         | Resource admission controls                       |
| Compromised provider             | Quarantine and revocation                         |
| Hidden remote transfer           | Explicit privacy and execution policies           |

All Rust implementation within this crate shall forbid unsafe code.

### PART XXXII — DIAGNOSTICS AND PERFORMANCE

### 86\. Diagnostics directory

```text
src/diagnostics/
├── mod.rs
├── dataset_health.rs
├── registry_health.rs
├── source_health.rs
├── ingestion_trace.rs
├── activation_trace.rs
├── resolution_trace.rs
├── freshness_report.rs
├── coverage_report.rs
├── quality_report.rs
├── error_codes.rs
├── metrics_contract.rs
└── redaction.rs
```

### 87\. Performance directory

```text
src/performance/
├── mod.rs
├── batch_processing.rs
├── streaming_ingestion.rs
├── incremental_indexing.rs
├── lazy_loading.rs
├── snapshot_reuse.rs
├── query_planning.rs
├── bounded_processing.rs
├── cache_contract.rs
├── memory_budget.rs
├── storage_budget.rs
└── bandwidth_budget.rs
```

### 88\. Scalability requirements

Reference Data shall scale from a small embedded currency and calendar catalogue to large collections of historical, regulatory, linguistic and statistical datasets.

| Environment               | Required optimisation                         |
| ------------------------- | --------------------------------------------- |
| Low-powered mobile device | Selective datasets and low memory consumption |
| Offline desktop           | Local indexing and incremental imports        |
| Small business server     | Shared verified datasets                      |
| Enterprise deployment     | Concurrent access and batch processing        |
| International institution | Distributed dataset availability              |
| Air-gapped environment    | Independently verifiable offline packages     |

There shall be no arbitrary hardcoded architectural maximum number of datasets, releases, records, jurisdictions or providers.

Practical resource limits shall remain configurable, measurable and enforceable.

### PART XXXIII — PROPOSED PUBLIC API

### 89\. Public crate interface

```rust
#![forbid(unsafe_code)]

pub mod foundation;
pub mod identifiers;
pub mod datasets;
pub mod records;
pub mod schemas;
pub mod registry;
pub mod sources;
pub mod providers;
pub mod provenance;
pub mod versioning;
pub mod temporal;
pub mod snapshots;
pub mod resolution;
pub mod lifecycle;
pub mod packages;
pub mod distribution;
pub mod diagnostics;
pub mod verification;
```

Internal implementation modules should remain private unless a genuine consumer requires their public contracts.

### 90\. Dataset resolution contract

```rust
pub trait ReferenceDataResolver {
    fn resolve(
        &self,
        request: &ReferenceRequest,
        snapshot: &DatasetSnapshot,
    ) -> Result<ReferenceResolution, ReferenceError>;
}
```

### 91\. Semantic validation contract

```rust
pub trait DatasetValidator {
    fn validate(
        &self,
        dataset: &StagedDataset,
    ) -> Result<ValidationReport, ReferenceError>;
}
```

Specialist validators shall be supplied through approved composition interfaces.

Reference Data must not directly import every financial domain to perform semantic validation.

### 92\. Snapshot contract

```rust
pub trait SnapshotRepository {
    fn load(
        &self,
        id: &SnapshotId,
    ) -> Result<DatasetSnapshot, ReferenceError>;
}
```

These interfaces are proposed design contracts, not existing compiled Rust implementations.

### 93\. Cargo manifest

```toml
[package]
name = "vimbai_reference_data"
version.workspace = true
edition.workspace = true
license.workspace = true
description = "Universal reference data infrastructure"

[dependencies]
serde = { workspace = true }
```

The final manifest must be reconciled with the actual workspace configuration and approved dependency versions.

### PART XXXIV — SCHEMAS AND DATA PACKAGING

### 94\. Schema structure

```text
schemas/
├── README.md
├── dataset/
│   ├── descriptor.schema.json
│   ├── manifest.schema.json
│   └── release.schema.json
├── records/
│   └── envelope.schema.json
├── sources/
│   ├── source.schema.json
│   └── provider.schema.json
├── provenance/
│   ├── provenance.schema.json
│   └── transformation.schema.json
├── licensing/
│   └── licence-reference.schema.json
├── snapshots/
│   └── snapshot.schema.json
├── packages/
│   └── package-manifest.schema.json
├── lifecycle/
│   └── transition.schema.json
└── resolution/
    ├── request.schema.json
    └── response.schema.json
```

Public interfaces shall be reconciled with Vimbai's existing `contracts/` infrastructure.

### 95\. Data directory

```text
data/
├── README.md
├── bootstrap/
│   ├── manifest.json
│   ├── dataset-references.json
│   └── integrity-manifest.json
├── source-registry/
│   ├── approved-sources.json
│   └── source-policy.json
├── licences/
│   └── licence-references.json
├── generated/
│   ├── dataset-index.json
│   ├── release-index.json
│   └── coverage-index.json
└── provenance/
    ├── generation-manifest.json
    └── source-references.json
```

Large historical datasets and commercially restricted resources should not automatically be committed to the Git repository.

Approved package distribution and storage infrastructure shall manage them.

### PART XXXV — VERIFICATION AND TESTING

### 96\. Verification directory

```text
src/verification/
├── mod.rs
├── invariant_checks.rs
├── manifest_verification.rs
├── provenance_verification.rs
├── release_verification.rs
├── snapshot_verification.rs
├── temporal_verification.rs
├── compatibility_verification.rs
├── distribution_verification.rs
├── historical_verification.rs
└── conformance_report.rs
```

### 97\. Test directory

```text
tests/
├── unit/
│   ├── dataset_identity.rs
│   ├── record_identity.rs
│   ├── versioning.rs
│   └── temporal_resolution.rs
├── integration/
│   ├── currency.rs
│   ├── jurisdiction.rs
│   ├── calendar.rs
│   ├── internationalisation.rs
│   ├── classification.rs
│   ├── standards.rs
│   ├── capabilities.rs
│   ├── accounting.rs
│   └── database.rs
├── conformance/
│   ├── dataset_contract.rs
│   ├── provider_contract.rs
│   ├── snapshot_contract.rs
│   └── package_contract.rs
├── ingestion/
│   ├── duplicate_records.rs
│   ├── malformed_records.rs
│   ├── interrupted_import.rs
│   └── large_dataset.rs
├── temporal/
│   ├── historical_resolution.rs
│   ├── future_effective.rs
│   ├── retrospective_correction.rs
│   └── knowledge_date.rs
├── security/
│   ├── forged_source.rs
│   ├── forged_approval.rs
│   ├── malicious_package.rs
│   ├── archive_traversal.rs
│   ├── downgrade.rs
│   └── scope_isolation.rs
├── concurrency/
│   ├── concurrent_readers.rs
│   ├── concurrent_activation.rs
│   └── snapshot_isolation.rs
├── offline/
│   ├── bootstrap.rs
│   ├── disconnected_resolution.rs
│   └── reconnect.rs
├── distributed/
│   ├── release_exchange.rs
│   ├── partition.rs
│   └── reconciliation.rs
├── resilience/
│   ├── interrupted_activation.rs
│   ├── corrupt_release.rs
│   └── recovery.rs
├── compatibility/
│   ├── legacy_currency_catalogue.rs
│   ├── schema_evolution.rs
│   └── release_migration.rs
├── property/
│   ├── deterministic_resolution.rs
│   ├── temporal_invariants.rs
│   └── snapshot_invariants.rs
└── regression/
    ├── unknown_currency_not_default.rs
    ├── historical_release_preserved.rs
    ├── partial_update_not_visible.rs
    └── no_financial_history_rewrite.rs
```

### 98\. Mandatory verification scenarios

| Scenario                                     | Expected result                                        |
| -------------------------------------------- | ------------------------------------------------------ |
| New currency introduced                      | Approved dataset update without posting-engine rewrite |
| Currency withdrawn                           | Historical currency remains identifiable               |
| Currency precision changes                   | Correct effective-dated metadata                       |
| Country introduces new classification        | Register new classification release                    |
| Tax parameters change retrospectively        | Preserve effective and knowledge dates                 |
| Unknown currency requested                   | Explicit unresolved outcome                            |
| Source artifact modified                     | Integrity verification fails                           |
| Unlicensed dataset supplied                  | Distribution blocked                                   |
| Two sources disagree                         | Explicit conflict assessment                           |
| Internet unavailable                         | Supported local resolution continues                   |
| Update interrupted                           | Previous valid snapshot remains                        |
| Two Books resolve concurrently               | Independent contexts preserved                         |
| Dataset activated during financial operation | Existing pinned inputs remain stable                   |
| Organisation attempts unauthorised override  | Override rejected                                      |
| Historical report reproduced                 | Original applicable reference inputs recoverable       |
| Dataset withdrawn                            | Existing ledger history unchanged                      |
| New language added                           | Approved resources registered                          |
| New industry introduced                      | No reference-data engine rewrite                       |
| Malicious archive imported                   | Reject or quarantine                                   |
| Dataset removed while required               | Retention or dependency policy blocks removal          |

### PART XXXVI — BENCHMARKING

### 99\. Benchmark directory

```text
benches/
├── dataset_registration.rs
├── record_lookup.rs
├── temporal_resolution.rs
├── historical_resolution.rs
├── snapshot_creation.rs
├── batch_resolution.rs
├── streaming_ingestion.rs
├── incremental_update.rs
├── concurrent_readers.rs
├── large_dataset_indexing.rs
├── package_verification.rs
└── constrained_device.rs
```

Benchmarks shall measure actual memory, storage, latency, throughput, bandwidth and recovery performance.

Performance targets must be based on supported deployment profiles rather than invented universal throughput figures.

### PART XXXVII — DOCUMENTATION

### 100\. Documentation directory

```text
docs/
├── README.md
├── architecture/
│   ├── overview.md
│   ├── responsibility_boundaries.md
│   ├── dependency_model.md
│   ├── authority_model.md
│   └── data_lifecycle.md
├── datasets/
│   ├── dataset_model.md
│   ├── registration.md
│   ├── manifests.md
│   ├── coverage.md
│   └── versioning.md
├── temporal/
│   ├── effective_time.md
│   ├── knowledge_time.md
│   ├── historical_resolution.md
│   └── retrospective_corrections.md
├── sources/
│   ├── source_registration.md
│   ├── provider_registration.md
│   ├── provenance.md
│   ├── licensing.md
│   └── trust.md
├── packages/
│   ├── installation.md
│   ├── distribution.md
│   ├── updates.md
│   └── offline_import.md
├── integration/
│   ├── common_foundations.md
│   ├── currency.md
│   ├── jurisdiction.md
│   ├── internationalisation.md
│   ├── capabilities.md
│   ├── accounting.md
│   ├── taxation.md
│   ├── runtime.md
│   └── persistence.md
├── operations/
│   ├── administration.md
│   ├── dataset_approval.md
│   ├── quality_management.md
│   ├── recovery.md
│   └── troubleshooting.md
└── verification/
    ├── conformance.md
    ├── security.md
    ├── historical_reproducibility.md
    ├── performance.md
    └── readiness.md
```

Every implemented module shall document its purpose, responsibilities, prohibited responsibilities, invariants, input contracts, output contracts, failure semantics and verification requirements.

### PART XXXVIII — WORLDWIDE EXPANSION MODEL

### 101\. Adding another country or jurisdiction

Adding support for another jurisdiction should ordinarily involve registering applicable resources rather than rewriting Reference Data.

### Universal Reference Data Engine

Zimbabwe

Independent applicable datasets

South Africa

Independent applicable datasets

United States

Independent applicable datasets

China

Independent applicable datasets

India

Independent applicable datasets

Brazil

Independent applicable datasets

United Kingdom

Independent applicable datasets

Additional jurisdictions

Independent applicable datasets

Illustrative expansion model, not a claim of current country-specific compliance.

### 102\. Jurisdiction-specific resources

| Resource                           | Semantic owner              |
| ---------------------------------- | --------------------------- |
| Currency definitions               | Currency                    |
| Territorial and legal identifiers  | Jurisdiction                |
| Languages and regional conventions | Internationalisation        |
| Public holidays                    | Calendar                    |
| Industry classifications           | Classification              |
| Accounting framework references    | Standards                   |
| Tax schedules                      | Taxation                    |
| Payroll parameters                 | Payroll                     |
| Social insurance parameters        | Applicable financial domain |
| Statistical datasets               | Statistics                  |
| Regulatory requirements            | Compliance                  |

Adding the resources is necessary but not always sufficient for supporting a country.

New legal requirements may require genuine changes within the relevant domain. The universal Reference Data engine should remain unchanged for ordinary dataset extensions.

### PART XXXIX — MANDATORY ARCHITECTURAL INVARIANTS

### 103\. Authority invariants

| ID      | Requirement                                            |
| ------- | ------------------------------------------------------ |
| REF-001 | Never duplicate Ledger Core                            |
| REF-002 | Never perform financial posting                        |
| REF-003 | Never duplicate monetary arithmetic                    |
| REF-004 | Never duplicate currency semantics                     |
| REF-005 | Never duplicate jurisdiction semantics                 |
| REF-006 | Never duplicate calendar calculations                  |
| REF-007 | Never duplicate internationalisation semantics         |
| REF-008 | Never duplicate tax calculations                       |
| REF-009 | Never duplicate actuarial calculations                 |
| REF-010 | Never duplicate valuation methodologies                |
| REF-011 | Never establish competing market observation authority |
| REF-012 | Never establish competing capability registry          |
| REF-013 | Never establish competing identity authority           |
| REF-014 | Never duplicate security enforcement                   |
| REF-015 | Never duplicate database engines                       |
| REF-016 | Never duplicate runtime scheduling                     |
| REF-017 | Never duplicate replication infrastructure             |
| REF-018 | Never duplicate event transport                        |

### 104\. Dataset invariants

| ID      | Requirement                                         |
| ------- | --------------------------------------------------- |
| REF-019 | Every dataset has stable identity                   |
| REF-020 | Every release has immutable identity                |
| REF-021 | Every dataset has semantic ownership                |
| REF-022 | Every approved release has provenance               |
| REF-023 | Every distributed release has integrity evidence    |
| REF-024 | Every release has applicable licensing metadata     |
| REF-025 | Every dataset declares coverage                     |
| REF-026 | Unknown data remains unknown                        |
| REF-027 | Missing values never silently become zero           |
| REF-028 | Conflicting sources remain distinguishable          |
| REF-029 | Historical releases remain identifiable             |
| REF-030 | Effective dates and knowledge dates remain distinct |
| REF-031 | Corrections preserve previous release evidence      |
| REF-032 | Dataset activation is explicitly validated          |
| REF-033 | Invalid datasets cannot become active               |
| REF-034 | Dataset dependencies are verified                   |
| REF-035 | Dataset schemas are versioned                       |
| REF-036 | Resolution outcomes are explainable                 |

### 105\. Security and resilience invariants

| ID      | Requirement                                          |
| ------- | ---------------------------------------------------- |
| REF-037 | Safe Rust only within crate implementation           |
| REF-038 | External datasets are untrusted until validated      |
| REF-039 | Source identity must be verified                     |
| REF-040 | Forged approval evidence must be rejected            |
| REF-041 | Malicious packages must be quarantined               |
| REF-042 | Private datasets remain scope-isolated               |
| REF-043 | Remote distribution respects sovereignty constraints |
| REF-044 | Unauthorised redistribution is prohibited            |
| REF-045 | Resource consumption is bounded                      |
| REF-046 | Partial updates remain invisible                     |
| REF-047 | Concurrent readers retain consistent snapshots       |
| REF-048 | Interrupted activation is recoverable                |
| REF-049 | Failed updates preserve valid prior state            |
| REF-050 | Offline operation remains supported                  |
| REF-051 | Provider failure does not corrupt unrelated datasets |
| REF-052 | Dataset removal never deletes ledger records         |
| REF-053 | Historical financial evidence remains reproducible   |
| REF-054 | Critical stale data is explicitly identified         |

### 106\. Extensibility invariants

| ID      | Requirement                                                      |
| ------- | ---------------------------------------------------------------- |
| REF-055 | Adding a country does not require engine rewriting               |
| REF-056 | Adding a dataset category is extensible                          |
| REF-057 | Adding a provider uses published contracts                       |
| REF-058 | Adding a language uses approved resources                        |
| REF-059 | Adding an industry uses registered datasets                      |
| REF-060 | No hardcoded exhaustive worldwide dataset inventory              |
| REF-061 | No arbitrary permanent record-count limits                       |
| REF-062 | Common foundations never depend on Reference Data                |
| REF-063 | Existing authoritative interfaces are preserved during migration |
| REF-064 | Generated metadata is reproducible                               |
| REF-065 | Empty placeholders do not satisfy readiness                      |
| REF-066 | Readiness requires independent evidence                          |

### PART XL — IMPLEMENTATION ROADMAP

### 107\. Ordered implementation programme

| Stage | Required work                                  |
| ----- | ---------------------------------------------- |
| 1     | Complete repository governance inspection      |
| 2     | Audit existing reference-data consumers        |
| 3     | Audit existing static catalogues               |
| 4     | Reconcile Currency design                      |
| 5     | Reconcile Jurisdiction design                  |
| 6     | Reconcile Calendar design                      |
| 7     | Reconcile Internationalisation design          |
| 8     | Reconcile Classification and Standards designs |
| 9     | Reconcile Market Data and Actuarial designs    |
| 10    | Reconcile Capabilities package architecture    |
| 11    | Reconcile Data and regulatory domains          |
| 12    | Approve responsibility boundaries              |
| 13    | Establish workspace crate                      |
| 14    | Implement foundation contracts                 |
| 15    | Implement dataset identities                   |
| 16    | Implement record envelopes                     |
| 17    | Implement schema references                    |
| 18    | Implement dataset registry                     |
| 19    | Implement dataset catalogue                    |
| 20    | Implement source registration                  |
| 21    | Implement provider contracts                   |
| 22    | Implement acquisition planning                 |
| 23    | Implement ingestion staging                    |
| 24    | Implement generic normalisation                |
| 25    | Implement semantic validation integration      |
| 26    | Implement quality assessment                   |
| 27    | Implement provenance                           |
| 28    | Implement licensing metadata                   |
| 29    | Implement trust evidence integration           |
| 30    | Implement immutable release versioning         |
| 31    | Implement effective-time resolution            |
| 32    | Implement knowledge-time resolution            |
| 33    | Implement historical preservation              |
| 34    | Implement immutable snapshots                  |
| 35    | Implement deterministic resolution             |
| 36    | Implement mapping datasets                     |
| 37    | Implement governance contracts                 |
| 38    | Implement stewardship contracts                |
| 39    | Implement scope isolation                      |
| 40    | Implement approved overrides                   |
| 41    | Implement dataset lifecycle                    |
| 42    | Implement atomic activation contracts          |
| 43    | Implement package manifests                    |
| 44    | Implement package verification                 |
| 45    | Implement distribution contracts               |
| 46    | Implement incremental updates                  |
| 47    | Implement offline bootstrap                    |
| 48    | Implement disconnected resolution              |
| 49    | Integrate Offline Sync                         |
| 50    | Implement distributed release contracts        |
| 51    | Implement federated release contracts          |
| 52    | Implement concurrency guarantees               |
| 53    | Implement recovery and reconciliation          |
| 54    | Integrate database adapters                    |
| 55    | Implement indexing and query                   |
| 56    | Implement retention policies                   |
| 57    | Implement legacy catalogue migration           |
| 58    | Integrate Events                               |
| 59    | Integrate Admin                                |
| 60    | Implement security validation                  |
| 61    | Implement privacy constraints                  |
| 62    | Implement diagnostics                          |
| 63    | Implement resource-aware performance           |
| 64    | Migrate existing currency consumers            |
| 65    | Integrate common foundation snapshots          |
| 66    | Integrate capability dependencies              |
| 67    | Verify historical financial reproducibility    |
| 68    | Execute security and conformance tests         |
| 69    | Execute concurrency and recovery tests         |
| 70    | Execute offline and distributed tests          |
| 71    | Execute compatibility tests                    |
| 72    | Execute performance benchmarks                 |
| 73    | Complete documentation                         |
| 74    | Complete independent architectural review      |
| 75    | Assess formal readiness                        |

### PART XLI — D4 READINESS

### 108\. Proposed acceptance checklist

Proposed Reference Data design acceptance gates

### 0 / 40

### 0%

Repository governance reconciled

Existing dataset consumers audited

Common foundation boundaries approved

Ledger Core independence verified

Capabilities integration reconciled

Market Data boundaries reconciled

Dataset identity contract specified

Record envelope specified

Schema ownership specified

Registry architecture specified

Source authority specified

Provider contracts specified

Acquisition pipeline specified

Ingestion pipeline specified

Quality policies specified

Provenance specified

Licensing specified

Trust evidence specified

Versioning specified

Effective-time semantics specified

Knowledge-time semantics specified

Historical preservation specified

Immutable snapshots specified

Resolution semantics specified

Scope isolation specified

Governance and approval specified

Dataset lifecycle specified

Atomic activation specified

Package architecture specified

Distribution and updates specified

Offline operation specified

Distributed and federated operation specified

Concurrency guarantees specified

Recovery architecture specified

Persistence boundaries specified

Retention requirements specified

Legacy currency migration specified

Security threat model completed

Independent verification specified

Formal D4 assessment completed

Reset checklist

This checklist is a proposed acceptance instrument. It is not an independently verified D4 assessment.

### PART XLII — LONG-TERM IMPACT ON VIMBAI

### 109\. What this crate enables

| Requirement                 | Architectural benefit                          |
| --------------------------- | ---------------------------------------------- |
| Worldwide expansion         | Independent jurisdiction datasets              |
| New currencies              | Versioned currency resources                   |
| New languages               | Independently distributed linguistic resources |
| Regulatory changes          | Effective-dated reference updates              |
| Historical accounting       | Reproducible reference snapshots               |
| International organisations | Consistent reference-data contracts            |
| Offline operation           | Locally installed verified datasets            |
| Self-hosting                | Independent dataset governance                 |
| Sovereignty                 | Controlled distribution and source selection   |
| Scalability                 | Selective installation and incremental updates |
| Resilience                  | Independent failure isolation                  |
| Security                    | Verified source and release evidence           |
| Maintainability             | Reduced duplication across domains             |
| Long-term preservation      | Historical releases and provenance             |

### 110\. Relationship with the other worldwide foundations

### Reference Data

What information is available, verified and applicable?

Common foundations

What does the information mean?

Capabilities

Which functionality is operationally available?

Financial domains

How should the information be applied?

Runtime

Where and how should operations execute?

### Vimbai

Worldwide · Offline-first · Extensible · Sovereign

### One authoritative Ledger Core

Financial integrity remains protected independently of changing reference datasets.

### PART XLIII — REPOSITORY VERIFICATION STATUS

### 111\. Actual inspection performed

| Inspection                             | Status                                |
| -------------------------------------- | ------------------------------------- |
| Repository access                      | Successful                            |
| Commit pinned                          | Verified                              |
| Reference Data directory absence       | Verified                              |
| Common directory inventory             | Complete                              |
| Platform directory inventory           | First page inspected; total retrieved |
| Existing currency catalogue source     | Opening sections inspected            |
| Existing currency functions            | Opening sections inspected            |
| Existing FX implementation             | Opening sections inspected            |
| Existing date implementation           | Opening sections inspected            |
| Currency design                        | Opening sections inspected            |
| Jurisdiction design                    | Opening sections inspected            |
| Market Data design                     | Opening sections inspected            |
| Internationalisation design            | Opening sections inspected            |
| Capabilities design                    | Opening sections inspected            |
| Relevant dependency rules              | Inspected                             |
| Complete sibling design reconciliation | Pending                               |
| Complete reference-data consumer audit | Pending                               |
| Full governance and workspace audit    | Pending                               |
| Dataset source licensing verification  | Pending                               |
| Compilation and testing                | Not executed                          |
| Repository modifications               | None                                  |
| Formal D4 certification                | Not established                       |

### 112\. Design decisions and limitations

The proposed directory structure, bitemporal dataset architecture, immutable snapshots, source governance, package contracts and lifecycle model are architectural recommendations grounded in the inspected repository.

The most important remaining work is a complete reconciliation of dataset ownership across all common foundation design documents, particularly Market Data, Currency, Jurisdiction, Calendar, Standards and Internationalisation.

That reconciliation is necessary to ensure Reference Data centralises shared operational infrastructure without duplicating semantic ownership.

No repository files have been changed, and no pull request has been created.

### PART XLIV — PERMANENT ARCHITECTURAL MANDATE

### 113\. Final specification

The `platform/reference-data/` crate shall become Vimbai's universal infrastructure for managing the reference information required to operate across different countries, jurisdictions, industries, languages, currencies, accounting frameworks and economic environments.

A change in the world's reference information should ordinarily require an approved dataset update rather than a rewrite of Vimbai.

Vimbai must remain capable of understanding both the present and the historical environments in which financial activities occurred.

Reference datasets shall be independently extensible, verifiable, versioned, recoverable, portable and available offline.

The crate shall preserve the independence of every existing financial and operational authority.

One reference-data infrastructure. Every supported jurisdiction. Every supported currency. Every supported language. Historical reproducibility. Independent semantic ownership. No duplication. One authoritative Ledger Core.


## Candidate 121: source-bound reconciliation (NotRun)

Pinned evidence: [rust/crates/platform/reference-data/REFERENCE-DATA-DESIGN.md](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/reference-data/REFERENCE-DATA-DESIGN.md#L174). Pinned master assigns reference dataset releases and provenance to Reference Data while Currency, Market Data and Accounting retain rate semantics, selection and treatment.

Reconciliation rule: Reference-data catalog observations retain release identity and provenance independently of selected financial semantics; the archived Rev170 path total is historical design scope, not evidence all contracts or runtime tests are qualified.

File-specific proposed acceptance (NotRun): Synthetic dataset release A and B contain equal displayed exchange-rate text but different provenance editions. Catalog report retains both release identities without selecting financial treatment or counting those designs as implemented.

Archived requirements retained below as proposed design, not runtime or coverage evidence.

### Rev170: Reference Data file-level implementation readiness

The pinned map contains 719 Rust paths. This overlay adds the remaining 719 colocated contracts and preserves original source and design content. [Acceptance and compatibility](REFERENCE-DATA-ACCEPTANCE-170.md) documents the qualified boundary; new acceptance is NotRun. Reference Data remains design-only. No workflow changed.
