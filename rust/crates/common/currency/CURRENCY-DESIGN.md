**Status:** design specification. It is not evidence that anything described here is implemented. **Start with "How the two halves fit together", the last section.**

### VIMBAI — Universal Currency Infrastructure

### Comprehensive design specification for `common/currency/`

| Document property       | Specification                                                 |
| ----------------------- | ------------------------------------------------------------- |
| Repository              | Benwellonedge28/Vimbai                                        |
| Inspected commit        | 83571470d7c9b6cfa8e92be95afe937887e904f0                      |
| Proposed directory      | rust/crates/common/currency/                                  |
| Proposed package        | vimbai_currency                                               |
| Architecture layer      | Common foundation                                             |
| Implementation language | Safe Rust                                                     |
| Target design readiness | D4                                                            |
| Deployment              | Offline, local, cloud, self-hosted, distributed and federated |
| Scope                   | Universal currency infrastructure                             |
| Status                  | Proposed expansion of existing functionality                  |

### 1\. Existing repository structure

I inspected the actual `rust/crates/common/` directory using the Repository Manager.

Vimbai already contains currency-related functionality. Therefore, this design must extract, reconcile and expand existing functionality rather than create a second competing currency system.

The verified directory structure is:

```text
rust/crates/common/
├── Cargo.toml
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

There is no independent `currency/` crate in this inspected directory.

The principal existing currency-related files are:

| Existing file     | Size         |
| ----------------- | ------------ |
| currencies.rs     | 5,504 bytes  |
| iso_currencies.rs | 19,551 bytes |
| money.rs          | 23,067 bytes |
| fx.rs             | 16,162 bytes |
| document_money.rs | 1,923 bytes  |

The new currency crate must preserve compatibility with existing consumers of these modules.

Repository evidence: [Common directory at inspected commit](https://github.com/Benwellonedge28/Vimbai/tree/83571470d7c9b6cfa8e92be95afe937887e904f0/rust/crates/common).

### 2\. Existing implementation assessment

The existing currency implementation establishes a useful foundation, but it must be expanded significantly to meet Vimbai's universal currency requirements.

### 2.1 `iso_currencies.rs`

The existing implementation defines:

```rust
pub struct IsoCurrency {
    pub code: &'static str,
    pub name: &'static str,
    pub minor_units: i64,
}
```

It also exposes:

```rust
pub const ISO_4217: &[IsoCurrency];

pub fn find(code: &str) -> Option<&'static IsoCurrency>;

pub fn catalogue() -> serde_json::Value;
```

The existing catalogue is a statically compiled Rust array. Currency lookup performs a linear search, and the catalogue function produces JSON for application consumers.

### 2.2 `currencies.rs`

The existing implementation provides:

| Function         | Current responsibility                    |
| ---------------- | ----------------------------------------- |
| currency()       | Currency lookup and validation            |
| decimal_places() | Currency minor-unit lookup                |
| written()        | Monetary amount formatting                |
| converted()      | Currency conversion using a supplied rate |
| same()           | Case-insensitive currency code comparison |

The module currently depends on `Money` and `IsoCurrency`.

### 2.3 Identified architectural limitations

| Existing behaviour                           | Required improvement                              |
| -------------------------------------------- | ------------------------------------------------- |
| Statically compiled currency catalogue       | Dynamically loadable, versioned registry          |
| Three-field currency definition              | Comprehensive currency metadata                   |
| Alphabetic code as identity                  | Permanent, namespaced currency identity           |
| Linear catalogue lookup                      | Indexed lookup and scalable discovery             |
| Unknown precision defaults to two            | Explicit unknown-currency error                   |
| Case-insensitive code equality               | Canonical identity comparison                     |
| Static string lifetimes                      | Snapshot-owned or shared immutable definitions    |
| JSON catalogue generated directly            | Typed catalogue with compatibility adapters       |
| Currency conversion mixed with metadata      | Preserve conversion in monetary/FX infrastructure |
| Active and historical entries mixed together | Explicit lifecycle and temporal status            |
| Catalogue size test exceeding 150 entries    | Exact source-based completeness verification      |
| Source-code updates for new currencies       | Authenticated data-only registry updates          |

One particularly important issue is the existing implementation of `decimal_places()`:

```rust
pub fn decimal_places(code: &str) -> i64 {
    find(code).map_or(2, |one| one.minor_units)
}
```

An unknown currency is assigned two decimal places. This behaviour must not be used in authoritative financial processing because an unknown currency's precision cannot safely be assumed.

The existing compatibility function may need to remain temporarily while consumers migrate to a fallible API.

The existing catalogue also includes both ZWG and ZWL, which is a useful starting point for historical support. However, it does not model their complete historical lifecycle.

Source files: [currencies.rs](https://github.com/Benwellonedge28/Vimbai/blob/83571470d7c9b6cfa8e92be95afe937887e904f0/rust/crates/common/src/currencies.rs) and [iso_currencies.rs](https://github.com/Benwellonedge28/Vimbai/blob/83571470d7c9b6cfa8e92be95afe937887e904f0/rust/crates/common/src/iso_currencies.rs).

### 3\. Purpose and architectural mandate

The `vimbai_currency` crate shall become Vimbai's authoritative source of currency identity, definitions, monetary-unit metadata, historical currency information and currency reference data.

Its purpose is to ensure that every Vimbai component understands currencies consistently, regardless of deployment environment, geographical location, organisation, accounting standard or book type.

The crate shall support:

* Every officially recognised currency worldwide.

* Every documented active and withdrawn ISO 4217 currency.

* Reliably documented historical currencies.

* Non-ISO monetary units.

* Digital and community currencies.

* Organisation-defined monetary units.

* Future currencies without application recompilation.

* Independent, offline and self-hosted currency registries.

No accounting engine, ledger, invoice service, payroll service or application interface shall maintain a competing authoritative currency catalogue.

### 4\. Fundamental architectural principles

| Principle           | Mandatory requirement                                    |
| ------------------- | -------------------------------------------------------- |
| Universal           | No geographical or political exclusion                   |
| Authoritative       | One canonical currency definition model                  |
| Offline-first       | Core operations require no network                       |
| Sovereign           | Independently managed registry support                   |
| Extensible          | New currencies through validated data                    |
| Deterministic       | Identical inputs and snapshots produce identical results |
| Immutable history   | Historical definitions remain reproducible               |
| Temporal            | Currency definitions have effective periods              |
| Exact               | No floating-point monetary metadata                      |
| Safe                | #![forbid(unsafe_code)]                                  |
| Modular             | Independent of business domains                          |
| Scalable            | No arbitrary hardcoded registry limits                   |
| Interoperable       | International identifiers and data standards             |
| Auditable           | Every authoritative definition has provenance            |
| Resilient           | Failed updates cannot destroy working registries         |
| Privacy-first       | No financial or personal data required                   |
| Accessible          | Currency recognition independent of subscription tiers   |
| Backward compatible | Existing financial records remain readable               |

### 5\. Architectural boundaries and non-duplication

The currency crate must not become a general financial services crate.

Proposed architectural dependency direction. Existing consumers require reconciliation before implementation.

### 5.1 Responsibility ownership

| Responsibility                      | Authoritative owner                   |
| ----------------------------------- | ------------------------------------- |
| Currency identity                   | Currency                              |
| ISO currency catalogue              | Currency                              |
| Currency minor units                | Currency                              |
| Currency symbols and names          | Currency                              |
| Currency lifecycle                  | Currency                              |
| Currency denomination metadata      | Currency                              |
| Currency redenomination definitions | Currency                              |
| Exact monetary arithmetic           | Existing Common / Money               |
| Monetary rounding execution         | Common / Money                        |
| Exchange-rate observations          | FX / Market data                      |
| Currency conversion calculations    | FX                                    |
| Transaction recording               | Ledger Core                           |
| Accounting recognition              | Accounting                            |
| Financial statement translation     | Accounting                            |
| Financial instrument definitions    | Financial Instruments                 |
| Physical measurement units          | Units                                 |
| General country definitions         | Jurisdiction                          |
| Cryptographic primitives            | Existing cryptographic infrastructure |
| User permissions                    | RBAC / ABAC / Security                |
| Persistent storage                  | Storage infrastructure                |
| Network distribution                | Synchronisation infrastructure        |
| Subscription enforcement            | Monetisation                          |
| User interface rendering            | Application interface                 |

### 5.2 Prohibited responsibilities

The currency crate must not implement double-entry bookkeeping, ledger balances, journal posting, exchange-rate forecasting, portfolio management, bank accounts, payment execution, currency trading, cryptocurrency wallets, accounting recognition, tax calculation or organisation management.

It shall supply the authoritative currency metadata those components require.

### 6\. Comprehensive target directory structure

The following is the proposed expansion of the existing currency implementation into an independent crate.

Directories containing datasets are not intended to duplicate canonical currency records. They contain source snapshots, indexes, manifests or references to canonical definitions.

```text
rust/crates/common/currency/
│
├── Cargo.toml
├── README.md
├── DESIGN.md
├── CHANGELOG.md
│
├── src/
│   ├── lib.rs
│   ├── error.rs
│   │
│   ├── identity/
│   │   ├── mod.rs
│   │   ├── currency_id.rs
│   │   ├── definition_id.rs
│   │   ├── namespace.rs
│   │   ├── identifier.rs
│   │   ├── alphabetic_code.rs
│   │   ├── numeric_code.rs
│   │   ├── external_identifier.rs
│   │   ├── canonical_identity.rs
│   │   ├── identity_resolution.rs
│   │   └── collision.rs
│   │
│   ├── definition/
│   │   ├── mod.rs
│   │   ├── currency.rs
│   │   ├── metadata.rs
│   │   ├── attributes.rs
│   │   ├── version.rs
│   │   ├── effective_period.rs
│   │   ├── completeness.rs
│   │   └── extensions.rs
│   │
│   ├── standards/
│   │   ├── mod.rs
│   │   ├── iso_4217/
│   │   │   ├── mod.rs
│   │   │   ├── alphabetic.rs
│   │   │   ├── numeric.rs
│   │   │   ├── minor_units.rs
│   │   │   ├── active.rs
│   │   │   ├── withdrawn.rs
│   │   │   ├── special_codes.rs
│   │   │   ├── amendment.rs
│   │   │   ├── source.rs
│   │   │   ├── parser.rs
│   │   │   └── conformance.rs
│   │   ├── non_iso/
│   │   │   ├── mod.rs
│   │   │   ├── registration.rs
│   │   │   ├── identifiers.rs
│   │   │   └── validation.rs
│   │   └── mappings/
│   │       ├── mod.rs
│   │       ├── legacy.rs
│   │       ├── external.rs
│   │       └── cross_reference.rs
│   │
│   ├── registry/
│   │   ├── mod.rs
│   │   ├── registry.rs
│   │   ├── reader.rs
│   │   ├── builder.rs
│   │   ├── registration.rs
│   │   ├── catalogue.rs
│   │   ├── lookup.rs
│   │   ├── query.rs
│   │   ├── pagination.rs
│   │   ├── indexes/
│   │   │   ├── mod.rs
│   │   │   ├── identity.rs
│   │   │   ├── alphabetic.rs
│   │   │   ├── numeric.rs
│   │   │   ├── namespace.rs
│   │   │   ├── temporal.rs
│   │   │   ├── jurisdiction.rs
│   │   │   └── classification.rs
│   │   ├── snapshots/
│   │   │   ├── mod.rs
│   │   │   ├── snapshot.rs
│   │   │   ├── snapshot_id.rs
│   │   │   ├── manifest.rs
│   │   │   ├── version.rs
│   │   │   ├── comparison.rs
│   │   │   └── retention.rs
│   │   ├── federation/
│   │   │   ├── mod.rs
│   │   │   ├── registry_identity.rs
│   │   │   ├── namespace_authority.rs
│   │   │   ├── registry_reference.rs
│   │   │   ├── conflict.rs
│   │   │   └── reconciliation.rs
│   │   └── overlay/
│   │       ├── mod.rs
│   │       ├── overlay.rs
│   │       ├── local.rs
│   │       ├── organisation.rs
│   │       └── resolution.rs
│   │
│   ├── classification/
│   │   ├── mod.rs
│   │   ├── classification.rs
│   │   ├── taxonomy.rs
│   │   ├── fiat.rs
│   │   ├── sovereign.rs
│   │   ├── regional.rs
│   │   ├── territorial.rs
│   │   ├── commodity_backed.rs
│   │   ├── precious_metal.rs
│   │   ├── international_unit.rs
│   │   ├── fund_unit.rs
│   │   ├── digital.rs
│   │   ├── community.rs
│   │   ├── complementary.rs
│   │   ├── private.rs
│   │   ├── historical.rs
│   │   └── custom.rs
│   │
│   ├── precision/
│   │   ├── mod.rs
│   │   ├── minor_units.rs
│   │   ├── precision_status.rs
│   │   ├── decimal_scale.rs
│   │   ├── subdivision.rs
│   │   ├── non_decimal.rs
│   │   ├── settlement_precision.rs
│   │   ├── display_precision.rs
│   │   ├── cash_increment.rs
│   │   ├── rounding_metadata.rs
│   │   └── precision_history.rs
│   │
│   ├── denomination/
│   │   ├── mod.rs
│   │   ├── denomination.rs
│   │   ├── denomination_id.rs
│   │   ├── banknote.rs
│   │   ├── coin.rs
│   │   ├── digital_unit.rs
│   │   ├── subdivision.rs
│   │   ├── circulation_status.rs
│   │   ├── issue_series.rs
│   │   ├── withdrawal.rs
│   │   └── catalogue.rs
│   │
│   ├── lifecycle/
│   │   ├── mod.rs
│   │   ├── status.rs
│   │   ├── transition.rs
│   │   ├── announcement.rs
│   │   ├── introduction.rs
│   │   ├── activation.rs
│   │   ├── circulation.rs
│   │   ├── suspension.rs
│   │   ├── withdrawal.rs
│   │   ├── demonetisation.rs
│   │   ├── redemption_period.rs
│   │   ├── replacement.rs
│   │   ├── reintroduction.rs
│   │   └── history.rs
│   │
│   ├── historical/
│   │   ├── mod.rs
│   │   ├── historical_definition.rs
│   │   ├── historical_identifier.rs
│   │   ├── historical_precision.rs
│   │   ├── historical_territory.rs
│   │   ├── historical_authority.rs
│   │   ├── historical_lookup.rs
│   │   ├── code_reuse.rs
│   │   ├── predecessor.rs
│   │   ├── successor.rs
│   │   └── timeline.rs
│   │
│   ├── redenomination/
│   │   ├── mod.rs
│   │   ├── event.rs
│   │   ├── ratio.rs
│   │   ├── effective_date.rs
│   │   ├── predecessor.rs
│   │   ├── successor.rs
│   │   ├── transition_period.rs
│   │   ├── redemption_terms.rs
│   │   ├── legal_reference.rs
│   │   └── validation.rs
│   │
│   ├── jurisdiction/
│   │   ├── mod.rs
│   │   ├── jurisdiction_reference.rs
│   │   ├── currency_usage.rs
│   │   ├── legal_tender.rs
│   │   ├── official_currency.rs
│   │   ├── parallel_currency.rs
│   │   ├── foreign_currency_usage.rs
│   │   ├── territorial_usage.rs
│   │   ├── effective_period.rs
│   │   └── usage_history.rs
│   │
│   ├── monetary_unions/
│   │   ├── mod.rs
│   │   ├── union_reference.rs
│   │   ├── shared_currency.rs
│   │   ├── membership.rs
│   │   ├── membership_history.rs
│   │   └── currency_transition.rs
│   │
│   ├── issuing_authorities/
│   │   ├── mod.rs
│   │   ├── authority_reference.rs
│   │   ├── authority_type.rs
│   │   ├── issuance_relationship.rs
│   │   ├── central_bank.rs
│   │   ├── monetary_authority.rs
│   │   ├── private_issuer.rs
│   │   ├── multiple_issuers.rs
│   │   └── historical_authority.rs
│   │
│   ├── digital/
│   │   ├── mod.rs
│   │   ├── digital_currency.rs
│   │   ├── network_reference.rs
│   │   ├── token_reference.rs
│   │   ├── native_currency.rs
│   │   ├── stablecoin.rs
│   │   ├── cbdc.rs
│   │   ├── wrapped_currency.rs
│   │   ├── digital_precision.rs
│   │   └── identity_validation.rs
│   │
│   ├── community/
│   │   ├── mod.rs
│   │   ├── community_currency.rs
│   │   ├── complementary_currency.rs
│   │   ├── local_currency.rs
│   │   ├── mutual_credit_unit.rs
│   │   ├── time_based_currency.rs
│   │   └── community_reference.rs
│   │
│   ├── custom/
│   │   ├── mod.rs
│   │   ├── custom_definition.rs
│   │   ├── namespace_registration.rs
│   │   ├── custom_identifier.rs
│   │   ├── custom_precision.rs
│   │   ├── custom_lifecycle.rs
│   │   ├── custom_extensions.rs
│   │   └── validation.rs
│   │
│   ├── localisation/
│   │   ├── mod.rs
│   │   ├── locale_reference.rs
│   │   ├── official_name.rs
│   │   ├── localised_name.rs
│   │   ├── alternative_name.rs
│   │   ├── plural_name.rs
│   │   ├── symbol.rs
│   │   ├── narrow_symbol.rs
│   │   ├── display_metadata.rs
│   │   ├── fallback.rs
│   │   └── cldr/
│   │       ├── mod.rs
│   │       ├── parser.rs
│   │       ├── mapping.rs
│   │       └── conformance.rs
│   │
│   ├── discovery/
│   │   ├── mod.rs
│   │   ├── search.rs
│   │   ├── filter.rs
│   │   ├── alias.rs
│   │   ├── name_search.rs
│   │   ├── code_search.rs
│   │   ├── symbol_search.rs
│   │   ├── territorial_search.rs
│   │   └── ambiguity.rs
│   │
│   ├── validation/
│   │   ├── mod.rs
│   │   ├── identity.rs
│   │   ├── code.rs
│   │   ├── precision.rs
│   │   ├── definition.rs
│   │   ├── effective_period.rs
│   │   ├── lifecycle.rs
│   │   ├── denomination.rs
│   │   ├── jurisdiction.rs
│   │   ├── relationships.rs
│   │   ├── uniqueness.rs
│   │   ├── completeness.rs
│   │   └── validation_report.rs
│   │
│   ├── provenance/
│   │   ├── mod.rs
│   │   ├── source_id.rs
│   │   ├── source_reference.rs
│   │   ├── source_authority.rs
│   │   ├── publication.rs
│   │   ├── evidence.rs
│   │   ├── verification_status.rs
│   │   ├── field_provenance.rs
│   │   ├── licensing.rs
│   │   └── source_history.rs
│   │
│   ├── integrity/
│   │   ├── mod.rs
│   │   ├── canonical_representation.rs
│   │   ├── digest_reference.rs
│   │   ├── manifest_validation.rs
│   │   ├── signature_envelope.rs
│   │   ├── verifier.rs
│   │   ├── trust_reference.rs
│   │   └── integrity_report.rs
│   │
│   ├── interoperability/
│   │   ├── mod.rs
│   │   ├── canonical_schema.rs
│   │   ├── schema_version.rs
│   │   ├── external_mapping.rs
│   │   ├── import.rs
│   │   ├── export.rs
│   │   ├── json.rs
│   │   ├── csv.rs
│   │   └── validation.rs
│   │
│   ├── compatibility/
│   │   ├── mod.rs
│   │   ├── legacy_iso_currency.rs
│   │   ├── legacy_catalogue.rs
│   │   ├── legacy_lookup.rs
│   │   ├── legacy_precision.rs
│   │   ├── legacy_code.rs
│   │   ├── migration_mapping.rs
│   │   └── compatibility_report.rs
│   │
│   ├── updates/
│   │   ├── mod.rs
│   │   ├── update_package.rs
│   │   ├── update_manifest.rs
│   │   ├── change_set.rs
│   │   ├── delta.rs
│   │   ├── staging.rs
│   │   ├── verification.rs
│   │   ├── activation.rs
│   │   ├── rollback.rs
│   │   ├── conflict.rs
│   │   ├── recovery.rs
│   │   └── update_report.rs
│   │
│   └── diagnostics/
│       ├── mod.rs
│       ├── registry_health.rs
│       ├── coverage_report.rs
│       ├── integrity_status.rs
│       ├── source_status.rs
│       └── diagnostic.rs
│
├── data/
│   ├── README.md
│   ├── sources/
│   │   ├── iso_4217/
│   │   │   ├── active/
│   │   │   ├── withdrawn/
│   │   │   └── amendments/
│   │   ├── central_banks/
│   │   ├── monetary_authorities/
│   │   ├── cldr/
│   │   ├── international/
│   │   └── historical/
│   ├── canonical/
│   │   ├── currencies/
│   │   ├── definitions/
│   │   ├── denominations/
│   │   ├── lifecycle/
│   │   ├── redenominations/
│   │   ├── jurisdiction_relationships/
│   │   └── authority_relationships/
│   ├── geographical/
│   │   ├── africa/
│   │   ├── asia/
│   │   ├── europe/
│   │   ├── north_america/
│   │   ├── south_america/
│   │   ├── oceania/
│   │   └── territories/
│   ├── classifications/
│   ├── localisation/
│   ├── historical/
│   ├── digital/
│   ├── community/
│   ├── schemas/
│   ├── snapshots/
│   ├── manifests/
│   └── licenses/
│
├── docs/
│   ├── architecture/
│   ├── contracts/
│   ├── decisions/
│   ├── standards/
│   ├── data_governance/
│   ├── security/
│   ├── migration/
│   ├── verification/
│   └── file_specifications/
│
├── tests/
│   ├── completeness/
│   ├── conformance/
│   ├── identity/
│   ├── registry/
│   ├── precision/
│   ├── denomination/
│   ├── historical/
│   ├── redenomination/
│   ├── jurisdiction/
│   ├── digital/
│   ├── community/
│   ├── custom/
│   ├── localisation/
│   ├── provenance/
│   ├── integrity/
│   ├── updates/
│   ├── recovery/
│   ├── compatibility/
│   ├── interoperability/
│   ├── concurrency/
│   ├── property/
│   ├── fuzz/
│   ├── offline/
│   ├── scale/
│   ├── integration/
│   └── fixtures/
│
└── benches/
    ├── lookup.rs
    ├── registry_loading.rs
    ├── search.rs
    ├── snapshot_validation.rs
    └── concurrent_readers.rs
```

This is a target structure. Modules should only be created when their responsibilities are implemented and independently justified; empty placeholder modules must not be counted as completed functionality.

### 7\. Universal currency coverage

### 7.1 Official currencies

The bundled baseline registry must include every applicable official currency from the authoritative ISO 4217 source snapshot.

Coverage must include all continents, dependent territories, monetary unions, special administrative regions, partially recognised jurisdictions and international monetary organisations.

No currency shall be excluded because of Vimbai's commercial availability, subscription policy or supported languages.

### 7.2 Historical currencies

The crate must preserve currencies that are no longer circulating, including:

* Withdrawn currencies.

* Replaced currencies.

* Demonetised currencies.

* Pre-ISO currencies.

* Currencies of former countries.

* Colonial currencies.

* Historical regional currencies.

* Currencies affected by redenomination.

* Currencies whose identifiers have subsequently been reused.

Historical records must remain readable indefinitely.

### 7.3 Special monetary units

| Example | Classification                            |
| ------- | ----------------------------------------- |
| XDR     | International reserve and accounting unit |
| XAU     | Gold monetary-unit code                   |
| XAG     | Silver monetary-unit code                 |
| XPT     | Platinum monetary-unit code               |
| XPD     | Palladium monetary-unit code              |
| CLF     | Indexed accounting unit                   |
| XTS     | Reserved testing code                     |
| XXX     | No-currency designation                   |

Reserved codes must not automatically be treated as ordinary currencies available for financial transactions.

Physical gold inventory remains the responsibility of commodities, units and inventory infrastructure. The currency crate only owns relevant monetary-unit definitions.

### 7.4 Digital currencies

The registry shall support native digital currencies, central bank digital currencies, stablecoins, community digital currencies and other explicitly registered monetary units.

Digital identity must distinguish between networks and token contracts. Two tokens using the same display ticker must not automatically be considered the same currency.

Cryptocurrency recognition must not imply that an asset qualifies as cash, legal tender or a financial instrument under applicable accounting standards.

The crate must not contain blockchain transaction execution, private-key custody or wallet functionality.

### 7.5 Community and alternative currencies

Support shall include local exchange systems, complementary currencies, mutual-credit units, time-based currencies, cooperative currencies and private monetary systems.

An organisation must be able to register its own monetary unit without modifying Vimbai's source code.

### 7.6 Future currencies

Adding a new currency must require only a validated registry definition and, where applicable, supporting lifecycle and jurisdiction information.

It must not require changes to:

* Ledger Core.

* Accounting.

* Payroll.

* Inventory.

* Financial reporting.

* Database schemas for ordinary currency additions.

* Application source code.

### 8\. Currency identity architecture

### 8.1 Permanent identity

The current implementation identifies currencies through alphabetic codes. This is insufficient for historical, custom and digital currencies.

The new implementation must distinguish:

| Identity             | Purpose                                      |
| -------------------- | -------------------------------------------- |
| CurrencyId           | Permanent canonical currency identity        |
| CurrencyDefinitionId | Identity of a specific definition revision   |
| CurrencyNamespace    | Authority or scope of the identity           |
| AlphabeticCode       | ISO or other alphabetic identifier           |
| NumericCode          | Official numeric identifier where applicable |
| ExternalIdentifier   | Identifier from another standard or registry |
| RegistrySnapshotId   | Exact registry version used for resolution   |

A currency's name, symbol, code or issuer display name must not determine its permanent identity.

### 8.2 Namespaces

Illustrative identity namespaces include:

```text
iso4217/
historical/
digital/
community/
organisation/
private/
international/
```

Namespaces shall be extensible rather than implemented as a permanently closed list.

### 8.3 Identity resolution

Resolution must support the following outcomes:

| Outcome    | Meaning                                           |
| ---------- | ------------------------------------------------- |
| Resolved   | Exactly one applicable currency identified        |
| Unknown    | No matching definition                            |
| Ambiguous  | Multiple applicable definitions                   |
| Historical | Definition exists for a historical period         |
| Reserved   | Identifier is not an ordinary monetary currency   |
| Unverified | Definition exists without sufficient verification |

A symbol such as `$` must never automatically resolve to USD without additional context.

### 9\. Canonical currency definition

The following Rust structure illustrates the intended data contract. Exact field types must be reconciled with existing common types before implementation.

```rust
pub struct CurrencyDefinition {
    pub identity: CurrencyId,
    pub definition_id: CurrencyDefinitionId,
    pub namespace: CurrencyNamespace,

    pub identifiers: CurrencyIdentifiers,
    pub names: CurrencyNames,
    pub classification: CurrencyClassification,

    pub precision: CurrencyPrecision,
    pub lifecycle: CurrencyLifecycle,
    pub effective_period: EffectivePeriod,

    pub issuing_authorities: Vec<AuthorityReference>,
    pub jurisdictions: Vec<CurrencyUsageReference>,

    pub denominations: Vec<DenominationReference>,
    pub relationships: Vec<CurrencyRelationship>,

    pub provenance: DefinitionProvenance,
    pub extensions: CurrencyExtensions,
}
```

The canonical definition shall not contain account balances, transaction amounts, exchange rates, user identities or ownership information.

Unknown information must be represented explicitly. Missing numeric codes, denominations, dates or minor-unit information must not be invented.

### 9.1 Definition versioning

A change to a currency's metadata creates a new immutable definition revision where necessary.

Previous revisions must remain available to financial records referencing them.

### 9.2 Extensible attributes

Extensions shall be namespaced, schema-versioned and validated.

Unknown extensions must not silently change financial semantics. Consumers that cannot interpret a financially significant extension must return an explicit unsupported-definition error.

### 10\. Precision and monetary arithmetic

Currency precision is metadata. Monetary arithmetic remains the responsibility of the existing `Money` infrastructure.

| Currency | Minor units |
| -------- | ----------- |
| USD      | 2           |
| EUR      | 2           |
| ZWG      | 2           |
| ZAR      | 2           |
| JPY      | 0           |
| KWD      | 3           |
| BHD      | 3           |
| CLF      | 4           |

The currency crate must distinguish:

* Official minor units.

* Internal monetary calculation precision.

* Display precision.

* Settlement precision.

* Cash rounding increments.

* Historical precision.

* Non-decimal subdivisions.

* Unknown or non-applicable precision.

### 10.1 Precision representation

```rust
pub enum MinorUnitDefinition {
    Decimal {
        scale: u32,
    },
    NonDecimal {
        subdivision: SubdivisionDefinition,
    },
    NotApplicable,
    Unknown,
}
```

This prevents the system from incorrectly treating unknown precision as zero or two.

### 10.2 Six-decimal wire boundary

Vimbai's previously established six-decimal monetary wire policy must remain separate from currency definitions.

A currency with greater precision must not silently lose information when transmitted through a narrower wire representation.

Where a wire format cannot represent an amount exactly, the relevant adapter must reject it or apply an explicitly authorised conversion policy.

The currency crate must not create a second `Money` implementation.

### 10.3 Cash rounding

Cash rounding increments may differ from official minor units.

For example, a currency can have two decimal minor units while physical cash settlements use increments of 0.05.

The currency crate defines the applicable increment and context. The monetary engine executes the rounding.

### 11\. Denomination infrastructure

The denomination module shall describe physical and digital monetary subdivisions.

A denomination definition may contain its canonical identity, associated currency, exact face-value representation, denomination type, issuing authority, issue series, effective period, circulation status and provenance.

Support shall include coins, banknotes, historical denominations, digital subdivisions and non-decimal monetary systems.

The crate must not implement cash-register balances, physical cash counting or inventory of individual banknotes.

### 12\. Currency lifecycle

Currency lifecycle information must be temporal and capable of representing multiple concurrent conditions.

Illustrative currency lifecycle. Actual currencies may follow different transitions or retain redemption rights after withdrawal.

Currency status must not be represented exclusively by an `active: bool` field.

A currency may be withdrawn from circulation while remaining redeemable. It may also be legal tender in one jurisdiction but not another.

Lifecycle and legal-tender relationships must therefore remain distinct.

### 13\. Historical currency infrastructure

The registry must support temporal queries for any reliably documented historical period.

For Zimbabwe, this includes definitions and historical relationships involving ZWD, ZWN, ZWR, ZWL and ZWG.

The system must preserve each applicable historical monetary definition rather than treating every Zimbabwean dollar as the same currency.

### Required temporal operations

| Operation                     | Result                                |
| ----------------------------- | ------------------------------------- |
| Resolve by code and date      | Applicable historical currency        |
| Resolve by permanent identity | Canonical currency                    |
| Resolve by definition ID      | Exact historical definition           |
| Retrieve predecessor          | Previous monetary unit                |
| Retrieve successor            | Replacement monetary unit             |
| Retrieve lifecycle history    | Documented status changes             |
| Retrieve historical precision | Precision applicable at that time     |
| Retrieve historical usage     | Applicable jurisdiction relationships |

Historical corrections must preserve both the original recorded definition and the subsequently corrected information.

### 14\. Redenomination infrastructure

Currency redenomination is not an ordinary foreign exchange observation.

A redenomination event shall define:

* Predecessor currency.

* Successor currency.

* Exact conversion ratio.

* Effective date.

* Legal authority.

* Transition period.

* Redemption conditions.

* Applicable rounding metadata.

* Supporting evidence.

For an illustrative redenomination:

1\\text{ new unit}=1,000\\text{ old units}

The currency crate stores the exact ratio and its authoritative definition.

The FX or monetary infrastructure performs the calculation, accounting determines the appropriate treatment, and Ledger Core records authorised transactions.

No registry update may automatically rewrite historical ledger entries.

### 15\. Jurisdiction and monetary union support

The currency crate shall own relationships between currencies and jurisdictions, not the complete geopolitical registry.

It must support:

| Relationship            | Meaning                                               |
| ----------------------- | ----------------------------------------------------- |
| Official currency       | Officially designated monetary unit                   |
| Legal tender            | Currency legally recognised for applicable settlement |
| Parallel currency       | Currency circulating alongside another                |
| Foreign currency usage  | Documented use of an external currency                |
| Territorial currency    | Currency associated with a territory                  |
| Monetary union currency | Currency shared by multiple jurisdictions             |
| Historical usage        | Previous currency relationship                        |

General jurisdiction identities should be referenced from the appropriate common infrastructure when available.

This avoids duplicating country definitions across currency, tax, compliance, accounting and other crates.

### 16\. Registry architecture

### 16.1 Registry layers

Bundled baseline registry

Verified global currency definitions available offline

Authenticated registry updates

New definitions, amendments and historical corrections

Federated registry extensions

Independently managed namespaces

Organisation and local overlays

Custom monetary units and local metadata

Deterministic registry resolution

Validated immutable currency snapshot

Local overlays must not silently override authoritative ISO definitions.

An organisation-defined currency using the code USD must remain distinct from the official US dollar.

### 16.2 Immutable snapshots

Every activated registry snapshot shall have a unique identity, schema version, source manifest, creation metadata, content digest and validation report.

Snapshots must be immutable after activation.

### 16.3 Concurrent access

The registry must support concurrent readers without exposing partially updated definitions.

An implementation may use immutable shared snapshots with atomic publication of a validated replacement.

Existing readers must be able to complete their operations against their pinned snapshot while new readers use the newly activated snapshot.

### 16.4 Indexes

Indexes shall support permanent identities, alphabetic codes, numeric codes, namespaces, historical periods, jurisdictions, classifications and external identifiers.

The current linear lookup should be replaced where appropriate with indexed lookup.

The registry must not impose an arbitrary maximum number of currencies.

### 17\. Registry public API

The following interfaces illustrate the intended public contract.

```rust
pub trait CurrencyRegistry {
    fn resolve(
        &self,
        query: &CurrencyQuery,
    ) -> Result<CurrencyResolution, CurrencyError>;

    fn definition(
        &self,
        id: &CurrencyDefinitionId,
    ) -> Result<CurrencyDefinitionRef, CurrencyError>;

    fn search(
        &self,
        query: &CurrencySearch,
    ) -> Result<CurrencySearchResult, CurrencyError>;

    fn snapshot_id(&self) -> &RegistrySnapshotId;
}
```

Additional interfaces should cover historical resolution, snapshot validation, catalogue iteration, source verification and registry construction.

The API must not require database access, network connectivity or an application runtime for ordinary lookup operations.

### 18\. Authoritative data sources

| Source                            | Responsibility                                   |
| --------------------------------- | ------------------------------------------------ |
| ISO 4217 Maintenance Agency — SIX | Official currency identifiers and minor units    |
| Unicode CLDR                      | Localised names, symbols and display metadata    |
| ISO 3166                          | External jurisdiction identifiers                |
| Central banks                     | Issuance, denominations and lifecycle            |
| Monetary authorities              | Monetary legislation and circulation information |
| IMF                               | International monetary units                     |
| Government publications           | Legal tender and redenomination                  |
| Historical archives               | Historical monetary definitions                  |
| Digital asset registries          | Digital currency identifiers                     |
| Community issuing authorities     | Community currency definitions                   |

Every dataset must be accompanied by provenance, publication date where available, retrieval information, applicable licensing terms and integrity metadata.

Authoritative source precedence must be field-specific. For example, a central bank may be authoritative for banknote circulation while ISO 4217 is authoritative for ISO currency identifiers.

The crate must not assume that every external dataset can legally be redistributed.

### 19\. Currency registry updates

* Obtain an authoritative source dataset.

* Validate source authenticity and licensing.

* Parse into canonical currency definitions.

* Reconcile identities and historical relationships.

* Detect conflicts, duplicates and invalid precision.

* Generate an immutable candidate snapshot.

* Execute completeness and conformance verification.

* Generate authenticated update metadata.

* Stage and verify the update locally.

* Atomically activate the validated snapshot.

* Retain historical snapshots and recovery information.

The currency crate shall validate update packages and define activation semantics.

Network downloading, persistent storage, cryptographic signing and distribution must use their respective infrastructure rather than being independently reimplemented inside currency.

Failed, incomplete, corrupted or unauthorised updates must leave the previous valid registry operational.

### 20\. Offline-first operation

A newly installed Vimbai application must have a verified baseline currency registry available locally.

| Operation                        | Internet required                 |
| -------------------------------- | --------------------------------- |
| Currency lookup                  | No                                |
| Currency validation              | No                                |
| Currency selection               | No                                |
| Historical currency lookup       | No, for bundled or imported data  |
| Minor-unit lookup                | No                                |
| Currency symbol lookup           | No                                |
| Custom currency registration     | No                                |
| Registry snapshot verification   | No, with available trust material |
| Import from local storage        | No                                |
| Registry update through network  | Yes                               |
| Retrieval of live exchange rates | External FX responsibility        |

Registry updates should also be importable from removable storage, local files, self-hosted servers and authenticated peer distribution.

No Vimbai installation should become unusable merely because its currency registry is temporarily outdated.

### 21\. Security and integrity

Currency definitions influence financial calculations and must therefore be treated as security-sensitive reference data.

| Threat                           | Required protection                           |
| -------------------------------- | --------------------------------------------- |
| Currency identity substitution   | Canonical identity verification               |
| Minor-unit manipulation          | Authenticated definition integrity            |
| Forged currency definitions      | Trusted provenance and signature verification |
| Malicious registry updates       | Staged validation                             |
| Unauthorised namespace claims    | Namespace authority validation                |
| Registry downgrade attacks       | Version and rollback policies                 |
| Corrupted snapshots              | Content-digest verification                   |
| Duplicate identifiers            | Collision detection                           |
| Malformed imports                | Safe parsing and resource budgets             |
| Cross-organisation contamination | Namespace and overlay isolation               |
| Unauthorised historical changes  | Immutable definition revisions                |

Cryptographic primitives must come from existing approved cryptographic infrastructure.

User authentication, access control and organisation permissions remain the responsibility of security, RBAC and ABAC.

### 22\. Resource management and scalability

The crate must operate from resource-constrained offline mobile devices to distributed institutional deployments.

It shall support configurable resource budgets, streaming dataset parsing, bounded import batches, indexed lookups, immutable shared definitions, efficient snapshot loading and paginated catalogue access.

No arbitrary fixed limit shall be imposed on currency definitions, namespaces, historical revisions, denominations or source records.

However, no hardcoded business limits does not mean unlimited memory consumption. Resource exhaustion must be prevented through configurable runtime budgets and safe failure handling.

Large custom registries must not require the entire registry to be copied for every lookup.

### 23\. Localisation and presentation

The crate shall provide currency presentation metadata for all supported locales where reliable data exists.

This includes official names, translated names, alternative names, plural forms, symbols, narrow symbols and display preferences.

For example:

| Currency | Possible presentation   |
| -------- | ----------------------- |
| USD      | US Dollar, USD, US$     |
| ZWG      | Zimbabwe Gold, ZWG, ZiG |
| JPY      | Japanese Yen, JPY, ¥    |
| EUR      | Euro, EUR, €            |
| GBP      | Pound Sterling, GBP, £  |

The same symbol may represent several currencies.

Localisation must not affect canonical identity or monetary calculations.

Actual monetary amount formatting remains in the appropriate monetary or presentation infrastructure.

### 24\. Interoperability

The currency crate shall provide versioned, typed import and export contracts.

Supported integration formats may include canonical JSON, CSV, ISO 4217 source formats and compatible external reference-data schemas.

The existing `catalogue()` JSON response must remain compatible during migration:

```json
{
  "currencies": [
    {
      "code": "USD",
      "name": "US Dollar",
      "decimal_places": 2
    }
  ],
  "count": 1
}
```

This legacy representation must be generated from the authoritative registry rather than from an independently maintained catalogue.

A newer versioned interface should expose canonical identities, definition versions, lifecycle, precision status and provenance.

### 25\. Integration with Ledger Core

Ledger Core must not maintain a separate currency registry.

The currency crate shall provide the metadata necessary to validate and resolve monetary units before authorised posting.

* Application receives a financial transaction.

* Currency identity is resolved against a pinned registry snapshot.

* Money and FX infrastructure validate applicable amounts and precision.

* Accounting determines the appropriate financial treatment.

* Ledger Core validates and records the authorised posting.

* Historical currency references remain reproducible.

The currency crate must not perform ledger posting or mutate journal entries.

A currency registry update must not change the monetary meaning of an already committed ledger entry.

Any required additions to ledger record formats must be separately designed and migrated through Ledger Core's existing contracts.

### 26\. Integration with other common crates

| Common component      | Currency integration                            |
| --------------------- | ----------------------------------------------- |
| Money                 | Currency precision metadata                     |
| Financial Instruments | Denomination and settlement currency references |
| Units                 | Physical-unit references where applicable       |
| Commodities           | Monetary-unit relationships                     |
| Jurisdiction          | Country and territory references                |
| Calendar              | Shared temporal conventions where required      |
| Classification        | External taxonomy references                    |
| Standards             | Standard identities and versions                |
| Market Data           | Canonical currency identities                   |
| Valuation             | Measurement currency references                 |
| Financial Mathematics | Calculation context                             |
| Contracts             | Contract denomination references                |
| Economic Events       | Currency identity references                    |

The currency crate must not depend on all these components merely because they consume currency information.

Dependency direction must remain acyclic.

### 27\. Integration with Vimbai Books

Currency recognition shall be available to every applicable book type.

| Book                       | Currency support |
| -------------------------- | ---------------- |
| Personal                   | Universal        |
| Household                  | Universal        |
| Community                  | Universal        |
| Sole Trader                | Universal        |
| Company                    | Universal        |
| Government                 | Universal        |
| International Organisation | Universal        |
| Future book types          | Universal        |

Books may have a functional currency, presentation currency, transaction currencies and organisation-approved currencies.

These are book-level accounting or policy configurations, not currency registry definitions.

Even users on the free subscription tier must be able to record transactions using their applicable currencies.

### 28\. Error architecture

Errors must be typed and machine-readable rather than represented exclusively by unstructured strings.

Proposed error categories include:

```text
CurrencyError
├── UnknownCurrency
├── AmbiguousCurrency
├── InvalidIdentifier
├── IdentifierCollision
├── NamespaceConflict
├── UnauthorisedNamespace
├── UnknownPrecision
├── UnsupportedPrecision
├── InvalidDefinition
├── InvalidEffectivePeriod
├── InvalidLifecycleTransition
├── InvalidDenomination
├── InvalidRedenomination
├── DefinitionNotFound
├── SnapshotNotFound
├── SnapshotConflict
├── UnsupportedSchema
├── InvalidManifest
├── IntegrityFailure
├── SignatureVerificationFailure
├── UntrustedSource
├── IncompleteSource
├── RegistryUpdateRejected
├── ResourceBudgetExceeded
└── CompatibilityFailure
```

Errors must distinguish missing information, invalid information, unsupported information and temporary operational failures.

No unknown currency may silently resolve to a default currency.

### 29\. Migration of existing implementation

The existing implementation must be migrated incrementally rather than deleted and rewritten without compatibility verification.

### 29.1 Existing file disposition

| Existing file                | Required action                                                                                 |
| ---------------------------- | ----------------------------------------------------------------------------------------------- |
| common/src/iso_currencies.rs | Extract catalogue ownership into the currency crate; retain compatibility interface temporarily |
| common/src/currencies.rs     | Extract currency lookup, identity and precision responsibilities; retain monetary wrappers      |
| common/src/money.rs          | Preserve authoritative monetary arithmetic                                                      |
| common/src/fx.rs             | Preserve FX responsibilities                                                                    |
| common/src/document_money.rs | Preserve document monetary responsibilities                                                     |
| common/src/ledger.rs         | Preserve existing ledger-related contracts                                                      |
| common/src/lib.rs            | Add compatible exports where necessary                                                          |
| common/Cargo.toml            | Introduce dependency on the currency crate                                                      |
| rust/Cargo.toml              | Register the new workspace member                                                               |

### 29.2 Migration phases

| Phase | Required work                                             |
| ----- | --------------------------------------------------------- |
| M1    | Inventory all existing currency consumers                 |
| M2    | Preserve existing catalogue and behavioural test fixtures |
| M3    | Define canonical currency identities and schemas          |
| M4    | Create independent currency registry infrastructure       |
| M5    | Import and reconcile existing currency definitions        |
| M6    | Add authoritative global datasets                         |
| M7    | Implement compatibility adapters                          |
| M8    | Migrate existing consumers incrementally                  |
| M9    | Verify historical and financial compatibility             |
| M10   | Remove duplicate authoritative catalogue ownership        |
| M11   | Deprecate obsolete compatibility functions                |
| M12   | Complete production-readiness verification                |

The existing `converted()` and `written()` functions must not be moved wholesale into currency because they depend on monetary arithmetic.

The currency crate should provide the metadata these functions consume.

### 29.3 Dependency migration

The proposed dependency direction is:

```text
vimbai_common
    └── vimbai_currency
```

The currency crate must not depend back on `vimbai_common` while Common depends on it.

Any shared primitive needed by both must be placed in an appropriate lower-level component or represented through a narrowly defined interface.

### 30\. Testing and verification

### 30.1 Completeness tests

The existing test that checks whether the catalogue contains more than 150 currencies must be strengthened.

A numerical threshold does not establish global completeness.

Completeness tests must compare the bundled registry against exact, versioned authoritative source datasets.

| Verification                                              | Acceptance target |
| --------------------------------------------------------- | ----------------- |
| Active ISO 4217 source coverage                           | 100%              |
| Withdrawn ISO 4217 source coverage                        | 100%              |
| Source jurisdiction relationships                         | 100%              |
| Required canonical identities                             | 100%              |
| Duplicate canonical identities                            | 0                 |
| Unresolved authoritative conflicts in activated snapshots | 0                 |
| Silent unknown-currency defaults                          | 0                 |
| Historical reference preservation                         | 100%              |
| Unsafe Rust in crate-owned code                           | 0                 |
| Arbitrary hardcoded currency-count limits                 | 0                 |

### 30.2 Identity tests

Tests must verify case handling, code reuse, namespace collisions, ambiguous symbols, historical identity resolution, digital-network distinctions and custom currency isolation.

### 30.3 Precision tests

Tests must cover zero-decimal currencies, three-decimal currencies, four-decimal currencies, greater-precision digital units, non-decimal subdivisions, unknown precision and non-applicable precision.

### 30.4 Historical tests

Tests must cover currency replacement, redenomination, withdrawal, reintroduction, overlapping circulation periods, historical precision changes and previously recorded definition references.

### 30.5 Concurrency tests

Tests must establish that concurrent readers see consistent snapshots, failed updates do not affect active readers, activation is atomic and pinned historical snapshots remain readable.

### 30.6 Property and fuzz tests

Malformed inputs, unexpected Unicode, duplicate identifiers, oversized records, invalid dates, invalid ratios, malformed manifests and corrupted datasets must not cause uncontrolled failures.

### 30.7 Integration tests

Integration verification must cover applicable consumers in Common, Money, FX, Accounting, Ledger Core, application runtimes, storage adapters and wire adapters.

Actual integration targets must be derived from the repository's dependency graph.

### 31\. Performance verification

Performance targets must be measured against deployment-specific resource profiles rather than invented universal limits.

| Operation           | Required characteristic               |
| ------------------- | ------------------------------------- |
| Identity lookup     | Indexed                               |
| Historical lookup   | Temporally indexed                    |
| Catalogue iteration | Streaming or paginated                |
| Registry update     | Atomic activation                     |
| Concurrent reads    | Consistent snapshots                  |
| Snapshot validation | Resource-budget aware                 |
| Registry import     | Incremental where appropriate         |
| Search              | Deterministic and scalable            |
| Mobile startup      | Compatible with constrained resources |

Benchmark results must include registry size, hardware profile, memory consumption, execution time and concurrency conditions.

### 32\. Documentation requirements

Every implemented source file must have a corresponding design contract following Vimbai's repository governance requirements.

The documentation must establish:

| Documentation section | Required content                        |
| --------------------- | --------------------------------------- |
| Purpose               | Why the file exists                     |
| Scope                 | Responsibilities owned by the file      |
| Non-scope             | Responsibilities explicitly excluded    |
| Public contracts      | Exposed types and operations            |
| Dependencies          | Permitted dependency direction          |
| Invariants            | Conditions that must always hold        |
| Error semantics       | Failure behaviour                       |
| Security              | Trust boundaries and threats            |
| Concurrency           | Shared-state and snapshot behaviour     |
| Resource management   | Memory and computational considerations |
| Compatibility         | Existing and future consumers           |
| Verification          | Required tests                          |
| Acceptance criteria   | Conditions for completion               |
| Freeze criteria       | Conditions for interface stability      |

The exact mandatory headings must be reconciled with the complete applicable `AGENTS.md` instructions before implementation.

### 33\. Design readiness and implementation gates

| Readiness area        | Required evidence                            |
| --------------------- | -------------------------------------------- |
| Repository inspection | Complete relevant source inspection          |
| Architecture          | Approved responsibility boundaries           |
| Dependency graph      | No circular dependencies                     |
| Data model            | Complete canonical schemas                   |
| Public API            | Explicit contracts and invariants            |
| Data governance       | Authoritative source and licensing policy    |
| Security              | Documented threat model                      |
| Historical integrity  | Immutable definition strategy                |
| Migration             | Verified consumer migration plan             |
| Testing               | Complete acceptance test specifications      |
| Documentation         | Per-file design contracts                    |
| D4                    | All applicable design requirements satisfied |

This document establishes the proposed architecture, but it must not be marked D4-complete until the remaining repository reconciliation and individual file specifications have been completed.

### 34\. Final acceptance criteria

The currency crate shall be considered production-ready only when all applicable requirements have been implemented and independently verified.

### Production-readiness checklist

0/20

Every active ISO 4217 currency included

Every officially documented withdrawn ISO 4217 currency included

Complete source-based currency coverage verification

Historical currency identities preserved

Custom and non-ISO currencies supported

Digital and community currencies supported

No silent currency or precision defaults

No duplicated authoritative currency catalogue

No duplicated Money or FX engine

No duplicated Ledger Core responsibilities

Authenticated registry updates

Atomic snapshot activation and recovery

Offline operation verified

Concurrent access verified

Historical precision and redenomination supported

All applicable consumers migrated

Existing financial records remain readable

Safe Rust requirements satisfied

Per-file documentation completed

Workspace and integration tests passing

Acceptance criteria for future verification, not a claim of completed implementation.

### 35\. Final architectural decision

The `vimbai_currency` crate shall be an independent, universal, extensible currency reference infrastructure within Vimbai's common foundation.

Its authoritative responsibility shall be:

> The identification, definition, classification, precision metadata, historical preservation, lifecycle, denomination, provenance, validation and versioned management of monetary units worldwide.

It shall enable Vimbai to recognise every officially documented currency, accommodate historical and alternative monetary systems, and support future currencies without rewriting accounting, ledger or other business components.

Adding a currency shall be a reference-data operation, not a software engineering project.

### Repository verification status

| Item                                           | Status                      |
| ---------------------------------------------- | --------------------------- |
| Actual repository accessed                     |                             |
| Commit pinned                                  |                             |
| Existing common directory inspected            |                             |
| Existing currencies.rs inspected               |                             |
| Existing ISO currency implementation inspected | Inspected relevant sections |
| Existing Common package manifest inspected     | Verified                    |
| Complete AGENTS.md inspection                  | Outstanding                 |
| Complete Money and FX source inspection        | Outstanding                 |
| All currency consumers audited                 | Outstanding                 |
| Complete Ledger Core reconciliation            | Outstanding                 |
| Authoritative global datasets imported         | Not performed               |
| Individual file design contracts               | Outstanding                 |
| D4 readiness                                   | Not yet certified           |
| Repository modifications                       | None                        |

The Repository Manager returned output-budget errors during larger source-reading requests. Consequently, I have not claimed to have completed a full repository audit.

The existing currency implementation and directory structure are repository-grounded. The expanded architecture, interfaces and directory hierarchy are proposed designs that must undergo the remaining dependency and governance reconciliation before implementation.


## Candidate 120: source-bound reconciliation (NotRun)

Pinned evidence: [rust/crates/common/currency/CURRENCY-DESIGN.md](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/common/currency/CURRENCY-DESIGN.md#L24). The pinned Common owner narrative preserves the quoted ownership boundary. Archived file-level coverage counts are planned scope, not a declaration that each target is reconciled or runtime-tested; held paths stay open.

Reconciliation rule: Currency display scale does not overwrite canonical amount bytes; owner identity and requested presentation remain separately typed. See [C02](CURRENCY-ACCEPTANCE-172.md#c02) (proposed NotRun).

File-specific proposed acceptance (NotRun): C02: 123.450001 renders 123.45 in the synthetic two-decimal view; decode canonical bytes and assert 123.450001 unchanged.

Archived requirements retained below as proposed design, not runtime or coverage evidence.

## Ownership

This file owns currency identity and quantum.

## Does not own

This file does not own durable journal effects, external payments or unrelated scope grants.

## Invariants

Revision 46 source observation at 2187ba166dcc (blob 5182f7e3b4c568b4928582775f023bce7c8ae712): Currency design is separate from the numerical Money type.
Proposed protected behavior: Pin catalogue revision and distinguish ISO/custom identity, settlement quantum and calculation scale.

## Integration

```text
verified scoped authority evidence
   ↓
currency identity and quantum
   ↓
authorized effect and evidence owners
```

## Scalability

No semantic limit is imposed on eligible scopes, grants or evidence history. Apply bounded work budgets.

## Determinism

Pin immutable revisions and deterministic decision inputs.

## Resource safety

Use bounded Safe Rust work; never log credentials or wait on remote dependencies under write locks.

## Errors

Distinguish denied, incomplete, stale, unavailable and unknown effect.

## Serialization

Keep exact decimal text, currency, input digest, cut and durable effect proof distinct; compatibility values cannot qualify as exact.

## Testing

Proposed acceptance IDs ML02, ML03 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---



### Rev172: Currency file-level implementation readiness

The pinned map contains 294 Rust paths. This overlay adds 294 scoped colocated contracts and preserves original source and design content. [Acceptance and compatibility](CURRENCY-ACCEPTANCE-172.md) documents the qualified boundary; new acceptance is NotRun. All identified mapped paths are now covered. This area remains design-only. No source or workflow changed.

---

## Reconciled requirements

This design has a second half: [RECONCILED-REQUIREMENTS.md](RECONCILED-REQUIREMENTS.md). Read both before implementing. This file governs scope, file paths and module layout; the second half adds requirements, interfaces and acceptance cases. A binding ADR outranks both. Where the two halves disagree and no ADR settles it, record the conflict and stop.


---

## How the two halves fit together

Compared on 2026-12-26. This section settles where this design and [RECONCILED-REQUIREMENTS.md](RECONCILED-REQUIREMENTS.md) differ. Read it
first: where it speaks, it governs both. The rules shared by all sixteen specialists are in
[COMMON-DESIGN.md](../COMMON-DESIGN.md), under "Rules for the sixteen specialists".

### Where each requirement goes

This design's file layout stands. The other half names some files that are not in it. Each such requirement (FC) goes to the files on the
right, under `src/`, and is not a file to create. The first file listed holds the function; the others hold the types and checks it uses.

| Requirement | Named in the other half as | Belongs to |
| --- | --- | --- |
| FC-157 | `compatibility/legacy.rs` | `compatibility/legacy_lookup.rs`, `compatibility/legacy_code.rs`, `compatibility/legacy_precision.rs` |
| FC-160 | `conversion/rates.rs` | **Financial Mathematics**: `currency_math/exchange_rate_direction.rs`, `currency_math/reciprocal_rate.rs` |
| FC-161 | `conversion/redenomination.rs` | `redenomination/event.rs`, `redenomination/ratio.rs`, `redenomination/effective_date.rs`, `redenomination/legal_reference.rs` |
| FC-162 | `conversion/rounding.rs` | **Financial Mathematics**: `currency_math/currency_conversion.rs`, `currency_math/conversion_difference.rs`; rounding itself is Common's |
| FC-166 | `identity/registry.rs` | `identity/identity_resolution.rs`, `historical/code_reuse.rs`, `historical/historical_lookup.rs`, `registry/lookup.rs` |

### Decisions

| Question | Decision |
| --- | --- |
| Converting money | This crate does not convert. Section 5.1 of this design gives conversion to exchange-rate code, so FC-160 and FC-162 go to Financial Mathematics. Banking still approves rates (ADR-012). `crates/common/src/fx.rs` stays until its users have moved |
| Direction of dependency | Section 29.3 has Common depend on this crate. ADR-019 forbids that. This crate depends on Common, and `currencies.rs` and `iso_currencies.rs` stay in Common until their users have moved |
| Unknown currency | It has no decimal places. The two-place default in `currencies.rs` is kept only for old callers |
| A change of currency units | 1,000 old to 1 new is a dated legal event between two identities. It is never an exchange rate and never edits an old amount |

### One definition each

These pairs share a name and would define the same thing twice. The file on the left defines it. The one on the right uses it and adds only
what its own folder needs.

| Defines | Uses |
| --- | --- |
| `denomination/subdivision.rs` | `precision/subdivision.rs` |
| `precision/minor_units.rs` | `standards/iso_4217/minor_units.rs` |
| `historical/predecessor.rs` | `redenomination/predecessor.rs` |
| `historical/successor.rs` | `redenomination/successor.rs` |
| `issuing_authorities/historical_authority.rs` | `historical/historical_authority.rs` |

### Still open

- The source of official currency data, and its licence, are not chosen. Until then the crate holds Vimbai's own table, with the changes of money
  the owner's users meet: Zimbabwe, the Caribbean guilder and the Bulgarian lev. The official ISO 4217 list is not copied.

### Built and still to build

Built on 2026-12-27, with tests: `error`, `identity` (codes, number, namespace, identity of a currency and of a definition), `precision/minor_units`,
`provenance/source_reference`, `classification`, `definition`, `redenomination` (ratio and event), `historical` (lookup and timeline), `registry`,
`discovery/search`, `custom/custom_definition`, `standards/iso_4217`, `jurisdiction`, `monetary_unions`, `issuing_authorities`,
`denomination`, `lifecycle`, `precision/cash_increment`, `redenomination/redemption_terms`,
`localisation`, `digital`, `community`, `discovery`, `interoperability`, `updates` and `diagnostics`.

A file whose subject is one value of a type in another file is not made; its page says where the subject is. The checks and the digest of `validation` and
`integrity` are in `registry` and `updates`.

Every page of this crate now says how it was built, or that it was not and why. Not built, because nothing in Vimbai needs them yet: a register run by
others, extensions, Unicode CLDR, a table for spreadsheets, five more indexes, the history of decimal places, and the benchmarks. Waiting for the owner: reading
the official ISO 4217 list, and signed lists of currencies.

The other tests this design names have not been written.
