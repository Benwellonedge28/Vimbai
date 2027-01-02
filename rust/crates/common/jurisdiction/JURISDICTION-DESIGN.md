**Status:** design specification. It is not evidence that anything described here is implemented. **Start with "How the two halves fit together", the last section.**

### VIMBAI — Universal Jurisdiction Infrastructure

### Comprehensive design document for `common/jurisdiction/`

The proposed `vimbai_jurisdiction` crate shall become Vimbai's authoritative common foundation for identifying, defining, classifying, resolving and preserving jurisdictions, territories, legal systems, administrative divisions, regulatory authorities and jurisdictional relationships worldwide.

Vimbai must be capable of serving individuals, households, communities, businesses, financial institutions, governments, multinational organisations and international institutions operating across different legal, economic, geographical and regulatory environments.

Adding a country, changing a territorial boundary, establishing a new regulatory authority or introducing a new jurisdictional arrangement must not require rewriting Vimbai's Accounting, Tax, Currency, Financial Instruments, Security or Ledger Core components.

The jurisdiction infrastructure shall be data-driven, historically aware, geographically inclusive, politically neutral in its representation of source claims, offline-first, sovereign, extensible and independently verifiable.

### 1\. Repository verification

I accessed the actual Vimbai repository through the Repository Manager and inspected the current common directory.

| Property                | Information                                                   |
| ----------------------- | ------------------------------------------------------------- |
| Repository              | Benwellonedge28/Vimbai                                        |
| Inspected commit        | f54657152668fa897240979147a642a45b78ade8                      |
| Proposed directory      | rust/crates/common/jurisdiction/                              |
| Proposed package        | vimbai_jurisdiction                                           |
| Architecture layer      | Common foundation                                             |
| Implementation language | Safe Rust                                                     |
| Target design readiness | D4                                                            |
| Proposed document       | JURISDICTION-DESIGN.md                                        |
| Deployment              | Offline, local, cloud, self-hosted, distributed and federated |

### 1.1 Verified existing common directory

```text
rust/crates/common/
├── Cargo.toml
├── currency/
│   └── CURRENCY-DESIGN.md
├── financial_instruments/
│   └── FINANCIAL-INSTRUMENTS.md
├── units/
│   └── UNITS-DESIGN.md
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

The Currency, Financial Instruments and Units design documents exist in the inspected commit.

The previously discussed Commodities design has not yet appeared in this commit. Neither `common/commodities/` nor `common/jurisdiction/` is present.

Therefore, Jurisdiction shall be introduced as a new specialist foundation, while reconciling any jurisdiction-related functionality already implemented elsewhere in Vimbai.

[View the verified common directory](https://github.com/Benwellonedge28/Vimbai/tree/f54657152668fa897240979147a642a45b78ade8/rust/crates/common).

### 1.2 Verified jurisdiction-related implementations

I also inspected the Rust crate directory listings and selected source files that already handle jurisdiction-related information.

| Existing source file                 | Verified behaviour                                                                           | Required integration                                      |
| ------------------------------------ | -------------------------------------------------------------------------------------------- | --------------------------------------------------------- |
| domains/taxation/src/rates.rs        | Matches tax rates against jurisdiction strings and effective dates                           | Adopt canonical jurisdiction references                   |
| domains/compliance/src/regulation.rs | Maintains company-specific regulatory compliance records containing jurisdiction information | Reference authoritative jurisdiction definitions          |
| domains/accounting/src/taxes.rs      | Maintains book-specific, effective-dated tax rules                                           | Preserve accounting ownership                             |
| platform/tenancy/src/organisation.rs | Manages organisations, memberships and book ownership                                        | Reference jurisdiction without changing tenancy ownership |
| domains/security/src/zero_trust.rs   | Evaluates access policies and records decisions                                              | Consume verified jurisdictional context                   |
| common/src/dates.rs                  | Provides shared calendar-day calculations                                                    | Reuse existing temporal primitives                        |
| common/src/currencies.rs             | Provides currency lookup, precision and monetary conversion helpers                          | Separate monetary identity from jurisdiction              |
| kernel/ledger-core/src/lib.rs        | Exposes double-entry, hash-chain, reversal and analytics functionality                       | Preserve ledger boundaries                                |

### 1.3 Existing architectural weaknesses relevant to jurisdiction

The inspected `domains/taxation/src/rates.rs` contains:

```rust
pub fn default_rate(tax_type: &str) -> &'static str {
    match tax_type {
        "vat" => "20",
        "gst" => "10",
        "sales_tax" => "8",
        "withholding_tax" => "15",
        "corporate_tax" | "income_tax" => "25",
        "capital_gains_tax" => "20",
        _ => "20",
    }
}
```

It also resolves applicable tax rates using jurisdiction strings:

```rust
pub fn applicable(
    rows: &[Value],
    tax_type: &str,
    jurisdiction: &str,
    day: &str,
) -> Option<Value>
```

This presents several architectural concerns.

| Existing behaviour                          | Concern                                                   | Target architecture                                   |
| ------------------------------------------- | --------------------------------------------------------- | ----------------------------------------------------- |
| Jurisdiction represented as text            | Ambiguous names and inconsistent identifiers              | Canonical JurisdictionId                              |
| Default tax percentages                     | May produce incorrect results across jurisdictions        | Authoritative tax rules or explicit unresolved status |
| First matching tax rate                     | Overlapping rules may produce order-dependent results     | Explicit precedence and conflict resolution           |
| Date comparisons using strings              | Requires strict temporal validation                       | Shared validated temporal contracts                   |
| Regulation jurisdiction represented as text | Difficult to establish consistent cross-domain references | Versioned jurisdiction references                     |

These weaknesses must be addressed through coordinated migration. The Jurisdiction crate itself must not take ownership of tax calculation or compliance enforcement.

### 1.4 Repository evidence

The following are actual inspected repository files:

* [Taxation rates](https://github.com/Benwellonedge28/Vimbai/blob/f54657152668fa897240979147a642a45b78ade8/rust/crates/domains/taxation/src/rates.rs)

* [Regulatory compliance](https://github.com/Benwellonedge28/Vimbai/blob/f54657152668fa897240979147a642a45b78ade8/rust/crates/domains/compliance/src/regulation.rs)

* [Accounting taxes](https://github.com/Benwellonedge28/Vimbai/blob/f54657152668fa897240979147a642a45b78ade8/rust/crates/domains/accounting/src/taxes.rs)

* [Organisation and tenancy](https://github.com/Benwellonedge28/Vimbai/blob/f54657152668fa897240979147a642a45b78ade8/rust/crates/platform/tenancy/src/organisation.rs)

* [Zero-trust security](https://github.com/Benwellonedge28/Vimbai/blob/f54657152668fa897240979147a642a45b78ade8/rust/crates/domains/security/src/zero_trust.rs)

* [Shared dates](https://github.com/Benwellonedge28/Vimbai/blob/f54657152668fa897240979147a642a45b78ade8/rust/crates/common/src/dates.rs)

* [Ledger Core](https://github.com/Benwellonedge28/Vimbai/blob/f54657152668fa897240979147a642a45b78ade8/rust/crates/kernel/ledger-core/src/lib.rs)

The inspection establishes the need for a shared jurisdiction foundation. Full source inspection and repository-wide consumer reconciliation remain necessary before D4 certification.

### 2\. Institutional purpose

The Jurisdiction crate shall provide Vimbai with a universal understanding of where, when, under whose authority and within which jurisdictional context an economic activity occurs.

It shall answer foundational questions such as:

* What jurisdiction is being referenced?

* Which territories and administrative divisions are associated with it?

* Which authorities exercise particular jurisdictional powers?

* Which jurisdictional relationships existed at a particular date?

* Which legal systems and regulatory frameworks are associated with it?

* Which jurisdictional claims overlap or conflict?

* Which jurisdictional definitions were applicable when a historical transaction occurred?

It must provide reference information without independently determining legal liability, calculating taxes, enforcing regulations or posting financial transactions.

### 3\. Fundamental objectives

| Objective            | Mandatory requirement                                                |
| -------------------- | -------------------------------------------------------------------- |
| Universality         | Support every documented jurisdiction worldwide                      |
| Extensibility        | Introduce new jurisdictions through validated reference data         |
| Historical integrity | Preserve previous jurisdictions and relationships                    |
| Sovereignty          | Support independent self-hosted registries                           |
| Offline-first        | Resolve locally available jurisdictional information offline         |
| Neutrality           | Represent competing territorial and jurisdictional claims accurately |
| Interoperability     | Support international and national identifiers                       |
| Determinism          | Reproduce results using the same inputs and registry snapshot        |
| Modularity           | Avoid duplication of other crates                                    |
| Security             | Authenticate authoritative reference-data updates                    |
| Scalability          | No arbitrary hardcoded jurisdiction-count limits                     |
| Localisation         | Support official, historical and regional names                      |
| Traceability         | Preserve authoritative sources and effective dates                   |
| Resilience           | Recover safely from failed registry updates                          |
| Longevity            | Accommodate future legal and territorial arrangements                |
| Accessibility        | Basic jurisdiction recognition independent of monetisation           |
| Privacy              | Avoid unnecessary collection of personal location information        |

### 4\. Understanding jurisdiction

A jurisdiction is not necessarily a country.

A jurisdiction represents a defined scope within which an authority exercises or claims particular powers.

Vimbai must distinguish the following concepts.

| Concept                 | Meaning                                             |
| ----------------------- | --------------------------------------------------- |
| Country                 | Geographical or political country reference         |
| State                   | Political or legal entity                           |
| Territory               | Defined geographical area                           |
| Administrative division | Subdivision established for administration          |
| Jurisdiction            | Scope of legal or regulatory authority              |
| Authority               | Institution exercising specified powers             |
| Legal system            | Framework of legal principles and institutions      |
| Regulatory regime       | Framework governing a particular activity           |
| Economic zone           | Area subject to defined economic arrangements       |
| Tax jurisdiction        | Scope within which particular taxation powers apply |
| Customs territory       | Area governed by a customs regime                   |
| Monetary jurisdiction   | Scope associated with monetary authority            |
| Governing law           | Law applicable to a particular legal relationship   |
| Legal venue             | Forum associated with dispute resolution            |

These concepts must have independent identities and explicit relationships.

### 5\. Universal jurisdiction coverage

Vimbai shall support jurisdictions across all geographical regions without restricting its registry to United Nations member states or ISO 3166 entries.

National jurisdictions

Countries, states and national legal systems

Subnational jurisdictions

Provinces, states, regions, districts and municipalities

Supranational jurisdictions

Regional unions and treaty-based institutions

Special jurisdictions

Economic zones, autonomous regions and special administrative areas

Functional jurisdictions

Tax, customs, judicial, regulatory and monetary authority

Historical jurisdictions

Former states, territories and previous administrative structures

Maritime jurisdictions

Territorial waters, maritime zones and applicable authority references

Transnational jurisdictions

Cross-border arrangements and overlapping authority

Indigenous and customary jurisdictions

Documented traditional and customary authority structures

Custom jurisdiction references

Private and local administrative classifications, clearly distinguished from public legal authority

The registry shall support disputed territories, partially recognised states, dependent territories and overlapping claims without automatically adopting one political interpretation as universally authoritative.

### 6\. Architectural responsibility boundaries

### 6.1 Responsibility ownership

| Responsibility                         | Owning component                                  |
| -------------------------------------- | ------------------------------------------------- |
| Jurisdiction identity                  | Jurisdiction                                      |
| Country and territory identity         | Jurisdiction                                      |
| Administrative divisions               | Jurisdiction                                      |
| Jurisdictional relationships           | Jurisdiction                                      |
| Authority reference definitions        | Jurisdiction                                      |
| Legal-system classification            | Jurisdiction                                      |
| Historical jurisdiction definitions    | Jurisdiction                                      |
| Jurisdictional scope matching          | Jurisdiction                                      |
| International country-code mappings    | Jurisdiction                                      |
| Regulatory authority references        | Jurisdiction                                      |
| Currency definitions                   | Currency                                          |
| Legal-tender currency relationships    | Currency, referencing Jurisdiction                |
| Monetary arithmetic                    | Money                                             |
| Exchange-rate calculation              | FX                                                |
| Physical measurement                   | Units                                             |
| Commodity definitions                  | Commodities                                       |
| Financial instrument definitions       | Financial Instruments                             |
| Actual organisation records            | Tenancy                                           |
| Personal identity                      | Identity                                          |
| Actual residence and domicile evidence | Relevant identity or business domain              |
| Tax rates and calculations             | Taxation                                          |
| Tax residency determination            | Taxation and applicable legal rules               |
| Accounting recognition                 | Accounting                                        |
| Accounting standards implementation    | Accounting                                        |
| Regulatory compliance evaluation       | Compliance                                        |
| Access-control decisions               | Security, RBAC and ABAC                           |
| Sanctions enforcement                  | Applicable compliance and security infrastructure |
| Financial recording                    | Ledger Core                                       |
| Database transactions                  | Storage infrastructure                            |
| Network distribution                   | Synchronisation infrastructure                    |
| Calendar arithmetic                    | Existing dates and future Calendar infrastructure |

Future component names describe proposed responsibility boundaries, not verified existing crates.

### 6.2 Conceptual architecture

Proposed dependency direction. The final Cargo dependency graph must be verified before implementation.

The Jurisdiction crate shall not depend on Taxation, Accounting, Compliance, Security, Tenancy or Ledger Core.

### 7\. Geographical coverage

The jurisdiction registry shall include documented jurisdictions across all geographical regions.

| Region               | Coverage                                                                        |
| -------------------- | ------------------------------------------------------------------------------- |
| Africa               | All national, subnational, regional and documented customary jurisdictions      |
| Asia                 | All national, territorial, autonomous and regional jurisdictions                |
| Europe               | National, regional, supranational and special jurisdictions                     |
| North America        | Federal, state, provincial, territorial and local jurisdictions                 |
| South America        | National, departmental, provincial and municipal jurisdictions                  |
| Oceania              | National, island, territorial and regional jurisdictions                        |
| Antarctica           | Treaty arrangements, documented claims and applicable jurisdictional references |
| International waters | Applicable maritime and international jurisdictional arrangements               |
| Outer space          | Documented treaty and registration-based jurisdictional references              |

Geographical categories shall be used for discovery and organisation of reference data, not as the primary identity mechanism.

No country or territory shall require a separate Rust implementation merely because it exists.

### 8\. National jurisdictions

National jurisdiction definitions shall support:

| Attribute                 | Requirement                            |
| ------------------------- | -------------------------------------- |
| Canonical identity        | Permanent jurisdiction reference       |
| Official name             | Versioned official names               |
| Alternative names         | Historical and regional aliases        |
| Country codes             | Applicable international identifiers   |
| Political structure       | Documented classification              |
| Legal systems             | References to applicable legal systems |
| Administrative divisions  | Explicit relationships                 |
| Government authorities    | Versioned authority references         |
| International memberships | Effective-dated relationships          |
| Territorial scope         | Documented geographical references     |
| Historical predecessors   | Explicit succession relationships      |
| Recognition status        | Source-attributed claims and positions |
| Effective period          | Temporal validity                      |

The registry must not assume that country identity, sovereign authority and territorial control are always identical.

### 9\. Subnational jurisdictions

Vimbai shall support arbitrary administrative and legal hierarchies.

Examples include states, provinces, regions, departments, prefectures, counties, districts, municipalities, boroughs, wards, villages, autonomous regions and documented traditional administrative areas.

Illustrative administrative hierarchy. Actual structures may contain overlapping relationships and additional levels.

The crate must not impose a fixed number of administrative levels.

### 10\. Federal and decentralised jurisdictions

Vimbai must support legal systems where authority is distributed across different levels of government.

Examples include federal systems, devolved governments, confederations, autonomous administrations and decentralised taxation arrangements.

A single economic transaction may involve national, state, provincial and municipal authorities simultaneously.

The jurisdiction model must therefore support multiple authority relationships instead of assuming that the national government controls every regulatory subject.

### 11\. Supranational and regional jurisdictions

The crate shall represent international and regional arrangements, including documented relationships involving:

| Organisation or arrangement            | Relevant reference scope                              |
| -------------------------------------- | ----------------------------------------------------- |
| African Union                          | Continental institutional relationships               |
| European Union                         | Supranational legal and regulatory arrangements       |
| East African Community                 | Regional integration                                  |
| Southern African Development Community | Regional cooperation                                  |
| African Continental Free Trade Area    | Trade agreement relationships                         |
| Southern African Customs Union         | Customs arrangements                                  |
| ASEAN                                  | Regional institutional relationships                  |
| MERCOSUR                               | Regional trade arrangements                           |
| CARICOM                                | Regional integration                                  |
| International organisations            | Treaty-based or institutional jurisdiction references |

Membership in an organisation does not automatically establish that every rule of that organisation applies to every transaction.

Each relationship must preserve its legal basis, effective period, scope and exceptions.

### 12\. Special jurisdictions

The architecture shall support special administrative regions, autonomous territories, free-trade zones, export-processing zones, special economic zones, free ports, bonded areas, international financial centres, special taxation districts, treaty-based areas and other documented jurisdictional arrangements.

A special economic zone may be geographically located inside a national jurisdiction while operating under distinct taxation or customs arrangements.

Its identity must remain independent of the surrounding jurisdiction.

### 13\. Indigenous, customary and traditional jurisdictions

Vimbai shall support documented customary and traditional authority structures where relevant to economic activity.

These may include customary land administration, traditional leadership structures, indigenous governance arrangements and community-based legal or administrative systems.

The crate shall preserve the source and nature of each authority claim.

It must not automatically assume that a customary authority has the same powers as a national government or that its authority is legally recognised in every context.

### 14\. Maritime, aviation and extraterritorial jurisdiction

| Category                      | Required representation                   |
| ----------------------------- | ----------------------------------------- |
| Territorial waters            | Documented territorial jurisdiction       |
| Contiguous zones              | Applicable functional authority           |
| Exclusive economic zones      | Documented resource-related jurisdiction  |
| Continental shelves           | Applicable resource and legal references  |
| International waters          | Relevant international arrangements       |
| Vessel registration           | Flag-state jurisdiction references        |
| Aircraft registration         | Applicable registration jurisdiction      |
| Airspace                      | Documented territorial authority          |
| Extraterritorial jurisdiction | Source-attributed legal scope             |
| Diplomatic arrangements       | Applicable treaty and immunity references |
| International installations   | Documented legal arrangements             |
| Space objects                 | Registration and treaty references        |

Vimbai must distinguish geographical location from legal jurisdiction.

For example, a vessel operating outside its flag state's territorial waters may remain subject to certain flag-state laws while also being subject to other applicable legal arrangements.

### 15\. Comprehensive proposed directory structure

The following is the proposed expanded architecture for the Jurisdiction crate.

All files and directories under `jurisdiction/` are new design targets.

```text
rust/crates/common/jurisdiction/
│
├── Cargo.toml
├── README.md
├── JURISDICTION-DESIGN.md
├── CHANGELOG.md
│
├── src/
│   ├── lib.rs
│   ├── error.rs
│   │
│   ├── identity/
│   │   ├── mod.rs
│   │   ├── jurisdiction_id.rs
│   │   ├── definition_id.rs
│   │   ├── territory_id.rs
│   │   ├── country_id.rs
│   │   ├── authority_id.rs
│   │   ├── legal_system_id.rs
│   │   ├── regime_id.rs
│   │   ├── namespace.rs
│   │   ├── external_identifier.rs
│   │   ├── canonical_identity.rs
│   │   ├── identity_resolution.rs
│   │   └── collision.rs
│   │
│   ├── definition/
│   │   ├── mod.rs
│   │   ├── jurisdiction.rs
│   │   ├── jurisdiction_definition.rs
│   │   ├── jurisdiction_kind.rs
│   │   ├── jurisdiction_name.rs
│   │   ├── jurisdiction_alias.rs
│   │   ├── jurisdiction_status.rs
│   │   ├── definition_version.rs
│   │   ├── effective_period.rs
│   │   ├── legal_basis.rs
│   │   └── extensions.rs
│   │
│   ├── classification/
│   │   ├── mod.rs
│   │   ├── classification.rs
│   │   ├── classification_system.rs
│   │   ├── classification_node.rs
│   │   ├── classification_graph.rs
│   │   ├── membership.rs
│   │   ├── mapping.rs
│   │   └── validation.rs
│   │
│   ├── geography/
│   │   ├── mod.rs
│   │   ├── geographical_reference.rs
│   │   ├── continent.rs
│   │   ├── region.rs
│   │   ├── subregion.rs
│   │   ├── territory_reference.rs
│   │   ├── geographical_scope.rs
│   │   ├── coordinate_reference.rs
│   │   ├── geometry_reference.rs
│   │   ├── boundary_reference.rs
│   │   ├── boundary_version.rs
│   │   ├── spatial_relationship.rs
│   │   └── spatial_evidence.rs
│   │
│   ├── countries/
│   │   ├── mod.rs
│   │   ├── country.rs
│   │   ├── country_definition.rs
│   │   ├── country_name.rs
│   │   ├── country_code.rs
│   │   ├── country_status.rs
│   │   ├── country_relationship.rs
│   │   └── historical_country.rs
│   │
│   ├── territories/
│   │   ├── mod.rs
│   │   ├── territory.rs
│   │   ├── territory_definition.rs
│   │   ├── territorial_scope.rs
│   │   ├── territorial_status.rs
│   │   ├── dependent_territory.rs
│   │   ├── autonomous_territory.rs
│   │   ├── overseas_territory.rs
│   │   ├── administered_territory.rs
│   │   ├── territorial_claim.rs
│   │   ├── overlapping_claim.rs
│   │   └── territorial_relationship.rs
│   │
│   ├── administrative/
│   │   ├── mod.rs
│   │   ├── division.rs
│   │   ├── division_kind.rs
│   │   ├── division_code.rs
│   │   ├── division_definition.rs
│   │   ├── hierarchy.rs
│   │   ├── administrative_scope.rs
│   │   ├── administrative_authority.rs
│   │   ├── subdivision_mapping.rs
│   │   └── local_government.rs
│   │
│   ├── political/
│   │   ├── mod.rs
│   │   ├── political_entity.rs
│   │   ├── sovereignty_reference.rs
│   │   ├── recognition_claim.rs
│   │   ├── recognition_source.rs
│   │   ├── governance_structure.rs
│   │   ├── constitutional_reference.rs
│   │   ├── federal_relationship.rs
│   │   ├── autonomy_reference.rs
│   │   └── effective_control_reference.rs
│   │
│   ├── authorities/
│   │   ├── mod.rs
│   │   ├── authority.rs
│   │   ├── authority_definition.rs
│   │   ├── authority_kind.rs
│   │   ├── authority_scope.rs
│   │   ├── authority_mandate.rs
│   │   ├── authority_relationship.rs
│   │   ├── delegation.rs
│   │   ├── succession.rs
│   │   │
│   │   ├── governmental/
│   │   │   ├── mod.rs
│   │   │   ├── national.rs
│   │   │   ├── regional.rs
│   │   │   ├── municipal.rs
│   │   │   └── administrative.rs
│   │   │
│   │   ├── regulatory/
│   │   │   ├── mod.rs
│   │   │   ├── financial.rs
│   │   │   ├── banking.rs
│   │   │   ├── securities.rs
│   │   │   ├── insurance.rs
│   │   │   ├── pensions.rs
│   │   │   ├── competition.rs
│   │   │   ├── privacy.rs
│   │   │   ├── environmental.rs
│   │   │   ├── labour.rs
│   │   │   └── sectoral.rs
│   │   │
│   │   ├── fiscal/
│   │   │   ├── mod.rs
│   │   │   ├── revenue_authority.rs
│   │   │   ├── customs_authority.rs
│   │   │   └── fiscal_authority.rs
│   │   │
│   │   ├── monetary/
│   │   │   ├── mod.rs
│   │   │   ├── central_bank.rs
│   │   │   └── monetary_authority.rs
│   │   │
│   │   └── judicial/
│   │       ├── mod.rs
│   │       ├── court_reference.rs
│   │       ├── tribunal_reference.rs
│   │       └── arbitration_reference.rs
│   │
│   ├── legal_systems/
│   │   ├── mod.rs
│   │   ├── legal_system.rs
│   │   ├── legal_system_definition.rs
│   │   ├── legal_family.rs
│   │   ├── legal_source.rs
│   │   ├── legal_basis.rs
│   │   ├── common_law_reference.rs
│   │   ├── civil_law_reference.rs
│   │   ├── customary_law_reference.rs
│   │   ├── religious_law_reference.rs
│   │   ├── mixed_system_reference.rs
│   │   ├── statutory_reference.rs
│   │   ├── judicial_reference.rs
│   │   └── legal_system_relationship.rs
│   │
│   ├── jurisdiction_types/
│   │   ├── mod.rs
│   │   ├── territorial.rs
│   │   ├── personal.rs
│   │   ├── subject_matter.rs
│   │   ├── functional.rs
│   │   ├── exclusive.rs
│   │   ├── concurrent.rs
│   │   ├── delegated.rs
│   │   ├── extraterritorial.rs
│   │   └── treaty_based.rs
│   │
│   ├── supranational/
│   │   ├── mod.rs
│   │   ├── supranational_entity.rs
│   │   ├── regional_union.rs
│   │   ├── economic_union.rs
│   │   ├── customs_union.rs
│   │   ├── monetary_union_reference.rs
│   │   ├── membership.rs
│   │   ├── delegated_competence.rs
│   │   ├── treaty_reference.rs
│   │   └── relationship.rs
│   │
│   ├── special_jurisdictions/
│   │   ├── mod.rs
│   │   ├── special_administrative_region.rs
│   │   ├── autonomous_region.rs
│   │   ├── special_economic_zone.rs
│   │   ├── free_trade_zone.rs
│   │   ├── export_processing_zone.rs
│   │   ├── free_port.rs
│   │   ├── bonded_area.rs
│   │   ├── financial_centre.rs
│   │   ├── special_tax_district.rs
│   │   └── treaty_area.rs
│   │
│   ├── customary/
│   │   ├── mod.rs
│   │   ├── customary_jurisdiction.rs
│   │   ├── traditional_authority.rs
│   │   ├── indigenous_jurisdiction.rs
│   │   ├── customary_scope.rs
│   │   └── recognition_reference.rs
│   │
│   ├── maritime/
│   │   ├── mod.rs
│   │   ├── maritime_zone.rs
│   │   ├── territorial_waters.rs
│   │   ├── contiguous_zone.rs
│   │   ├── exclusive_economic_zone.rs
│   │   ├── continental_shelf.rs
│   │   ├── international_waters.rs
│   │   ├── flag_state_reference.rs
│   │   └── maritime_authority.rs
│   │
│   ├── aviation/
│   │   ├── mod.rs
│   │   ├── airspace_reference.rs
│   │   ├── registration_jurisdiction.rs
│   │   └── aviation_authority.rs
│   │
│   ├── extraterritorial/
│   │   ├── mod.rs
│   │   ├── extraterritorial_scope.rs
│   │   ├── diplomatic_reference.rs
│   │   ├── immunity_reference.rs
│   │   ├── international_installation.rs
│   │   ├── space_registration_reference.rs
│   │   └── treaty_scope.rs
│   │
│   ├── functional/
│   │   ├── mod.rs
│   │   │
│   │   ├── taxation/
│   │   │   ├── mod.rs
│   │   │   ├── tax_jurisdiction.rs
│   │   │   ├── tax_authority_reference.rs
│   │   │   ├── tax_regime_reference.rs
│   │   │   ├── fiscal_scope.rs
│   │   │   ├── tax_treaty_reference.rs
│   │   │   └── special_tax_area.rs
│   │   │
│   │   ├── customs/
│   │   │   ├── mod.rs
│   │   │   ├── customs_territory.rs
│   │   │   ├── customs_union.rs
│   │   │   ├── customs_authority_reference.rs
│   │   │   ├── customs_regime_reference.rs
│   │   │   └── customs_scope.rs
│   │   │
│   │   ├── monetary/
│   │   │   ├── mod.rs
│   │   │   ├── monetary_jurisdiction.rs
│   │   │   ├── monetary_authority_reference.rs
│   │   │   └── monetary_scope.rs
│   │   │
│   │   ├── financial/
│   │   │   ├── mod.rs
│   │   │   ├── financial_jurisdiction.rs
│   │   │   ├── banking_scope.rs
│   │   │   ├── securities_scope.rs
│   │   │   ├── insurance_scope.rs
│   │   │   └── financial_regulator_reference.rs
│   │   │
│   │   ├── judicial/
│   │   │   ├── mod.rs
│   │   │   ├── judicial_jurisdiction.rs
│   │   │   ├── court_scope.rs
│   │   │   ├── tribunal_scope.rs
│   │   │   └── venue_reference.rs
│   │   │
│   │   ├── labour/
│   │   │   ├── mod.rs
│   │   │   ├── labour_jurisdiction.rs
│   │   │   └── employment_scope.rs
│   │   │
│   │   ├── environmental/
│   │   │   ├── mod.rs
│   │   │   ├── environmental_jurisdiction.rs
│   │   │   └── resource_authority_scope.rs
│   │   │
│   │   └── data_protection/
│   │       ├── mod.rs
│   │       ├── privacy_jurisdiction.rs
│   │       ├── data_protection_authority.rs
│   │       └── territorial_scope_reference.rs
│   │
│   ├── regimes/
│   │   ├── mod.rs
│   │   ├── regime.rs
│   │   ├── regime_id.rs
│   │   ├── regime_kind.rs
│   │   ├── regime_reference.rs
│   │   ├── regime_scope.rs
│   │   ├── regime_version.rs
│   │   ├── regime_relationship.rs
│   │   └── legal_basis_reference.rs
│   │
│   ├── relationships/
│   │   ├── mod.rs
│   │   ├── relationship.rs
│   │   ├── relationship_kind.rs
│   │   ├── relationship_graph.rs
│   │   ├── parent.rs
│   │   ├── child.rs
│   │   ├── containment.rs
│   │   ├── overlap.rs
│   │   ├── membership.rs
│   │   ├── delegation.rs
│   │   ├── association.rs
│   │   ├── recognition.rs
│   │   ├── succession.rs
│   │   ├── precedence_reference.rs
│   │   └── validation.rs
│   │
│   ├── scope/
│   │   ├── mod.rs
│   │   ├── jurisdiction_scope.rs
│   │   ├── geographical_scope.rs
│   │   ├── personal_scope.rs
│   │   ├── subject_scope.rs
│   │   ├── activity_scope.rs
│   │   ├── sector_scope.rs
│   │   ├── temporal_scope.rs
│   │   ├── scope_constraint.rs
│   │   ├── scope_exception.rs
│   │   └── scope_match.rs
│   │
│   ├── context/
│   │   ├── mod.rs
│   │   ├── jurisdiction_context.rs
│   │   ├── incorporation_reference.rs
│   │   ├── residence_reference.rs
│   │   ├── domicile_reference.rs
│   │   ├── citizenship_reference.rs
│   │   ├── tax_residency_reference.rs
│   │   ├── establishment_reference.rs
│   │   ├── transaction_location.rs
│   │   ├── asset_location.rs
│   │   ├── service_location.rs
│   │   ├── delivery_location.rs
│   │   ├── governing_law_reference.rs
│   │   ├── venue_reference.rs
│   │   ├── data_location_reference.rs
│   │   └── context_evidence.rs
│   │
│   ├── resolution/
│   │   ├── mod.rs
│   │   ├── resolver.rs
│   │   ├── resolution_request.rs
│   │   ├── resolution_result.rs
│   │   ├── identity_resolution.rs
│   │   ├── code_resolution.rs
│   │   ├── name_resolution.rs
│   │   ├── territorial_resolution.rs
│   │   ├── historical_resolution.rs
│   │   ├── scope_resolution.rs
│   │   ├── candidate.rs
│   │   ├── ambiguity.rs
│   │   ├── conflicting_claim.rs
│   │   └── resolution_evidence.rs
│   │
│   ├── recognition/
│   │   ├── mod.rs
│   │   ├── recognition_claim.rs
│   │   ├── claimant_reference.rs
│   │   ├── recognition_position.rs
│   │   ├── disputed_status.rs
│   │   ├── competing_claim.rs
│   │   ├── source_perspective.rs
│   │   └── claim_history.rs
│   │
│   ├── treaties/
│   │   ├── mod.rs
│   │   ├── treaty_reference.rs
│   │   ├── agreement_reference.rs
│   │   ├── party_reference.rs
│   │   ├── participation_status.rs
│   │   ├── territorial_application.rs
│   │   ├── reservations_reference.rs
│   │   ├── effective_period.rs
│   │   └── withdrawal_reference.rs
│   │
│   ├── standards/
│   │   ├── mod.rs
│   │   ├── standard_reference.rs
│   │   ├── standard_version.rs
│   │   ├── external_mapping.rs
│   │   │
│   │   ├── iso_3166/
│   │   │   ├── mod.rs
│   │   │   ├── alpha2.rs
│   │   │   ├── alpha3.rs
│   │   │   ├── numeric.rs
│   │   │   ├── subdivisions.rs
│   │   │   ├── formerly_used.rs
│   │   │   ├── mapping.rs
│   │   │   └── validation.rs
│   │   │
│   │   ├── un_m49/
│   │   │   ├── mod.rs
│   │   │   ├── country_area_code.rs
│   │   │   ├── region.rs
│   │   │   └── mapping.rs
│   │   │
│   │   ├── un_locode/
│   │   │   ├── mod.rs
│   │   │   ├── location_reference.rs
│   │   │   └── jurisdiction_mapping.rs
│   │   │
│   │   ├── gleif/
│   │   │   ├── mod.rs
│   │   │   └── jurisdiction_mapping.rs
│   │   │
│   │   ├── national/
│   │   │   ├── mod.rs
│   │   │   ├── administrative_codes.rs
│   │   │   └── authority_codes.rs
│   │   │
│   │   └── cross_reference/
│   │       ├── mod.rs
│   │       ├── equivalence.rs
│   │       └── mapping_validation.rs
│   │
│   ├── temporal/
│   │   ├── mod.rs
│   │   ├── effective_period.rs
│   │   ├── publication_time.rs
│   │   ├── knowledge_time.rs
│   │   ├── temporal_query.rs
│   │   ├── temporal_relationship.rs
│   │   └── date_integration.rs
│   │
│   ├── historical/
│   │   ├── mod.rs
│   │   ├── historical_jurisdiction.rs
│   │   ├── historical_country.rs
│   │   ├── historical_territory.rs
│   │   ├── historical_authority.rs
│   │   ├── historical_boundary.rs
│   │   ├── historical_code.rs
│   │   ├── predecessor.rs
│   │   ├── successor.rs
│   │   ├── timeline.rs
│   │   └── historical_lookup.rs
│   │
│   ├── lifecycle/
│   │   ├── mod.rs
│   │   ├── establishment.rs
│   │   ├── activation.rs
│   │   ├── renaming.rs
│   │   ├── boundary_change.rs
│   │   ├── authority_change.rs
│   │   ├── subdivision.rs
│   │   ├── merger.rs
│   │   ├── dissolution.rs
│   │   ├── succession.rs
│   │   ├── withdrawal.rs
│   │   └── lifecycle_event.rs
│   │
│   ├── localisation/
│   │   ├── mod.rs
│   │   ├── locale_reference.rs
│   │   ├── official_name.rs
│   │   ├── localised_name.rs
│   │   ├── historical_name.rs
│   │   ├── alternative_name.rs
│   │   ├── transliteration.rs
│   │   ├── regional_alias.rs
│   │   └── display_metadata.rs
│   │
│   ├── registry/
│   │   ├── mod.rs
│   │   ├── registry.rs
│   │   ├── registry_reader.rs
│   │   ├── registry_builder.rs
│   │   ├── registration.rs
│   │   ├── catalogue.rs
│   │   ├── lookup.rs
│   │   ├── query.rs
│   │   ├── pagination.rs
│   │   │
│   │   ├── indexes/
│   │   │   ├── mod.rs
│   │   │   ├── identity.rs
│   │   │   ├── country_code.rs
│   │   │   ├── name.rs
│   │   │   ├── territory.rs
│   │   │   ├── authority.rs
│   │   │   ├── classification.rs
│   │   │   ├── relationship.rs
│   │   │   └── temporal.rs
│   │   │
│   │   ├── snapshots/
│   │   │   ├── mod.rs
│   │   │   ├── snapshot.rs
│   │   │   ├── snapshot_id.rs
│   │   │   ├── manifest.rs
│   │   │   ├── comparison.rs
│   │   │   └── retention.rs
│   │   │
│   │   ├── federation/
│   │   │   ├── mod.rs
│   │   │   ├── registry_identity.rs
│   │   │   ├── namespace_authority.rs
│   │   │   ├── conflict.rs
│   │   │   └── reconciliation.rs
│   │   │
│   │   └── overlays/
│   │       ├── mod.rs
│   │       ├── local.rs
│   │       ├── organisation.rs
│   │       ├── private.rs
│   │       └── resolution.rs
│   │
│   ├── discovery/
│   │   ├── mod.rs
│   │   ├── search.rs
│   │   ├── filter.rs
│   │   ├── name_search.rs
│   │   ├── code_search.rs
│   │   ├── territory_search.rs
│   │   ├── authority_search.rs
│   │   ├── historical_search.rs
│   │   └── ambiguity.rs
│   │
│   ├── custom/
│   │   ├── mod.rs
│   │   ├── custom_reference.rs
│   │   ├── custom_namespace.rs
│   │   ├── administrative_overlay.rs
│   │   ├── private_scope.rs
│   │   ├── registration.rs
│   │   └── validation.rs
│   │
│   ├── validation/
│   │   ├── mod.rs
│   │   ├── identity.rs
│   │   ├── definition.rs
│   │   ├── country.rs
│   │   ├── territory.rs
│   │   ├── administrative.rs
│   │   ├── authority.rs
│   │   ├── legal_system.rs
│   │   ├── relationship.rs
│   │   ├── scope.rs
│   │   ├── context.rs
│   │   ├── recognition.rs
│   │   ├── treaty.rs
│   │   ├── temporal.rs
│   │   ├── standards.rs
│   │   ├── registry.rs
│   │   └── validation_report.rs
│   │
│   ├── provenance/
│   │   ├── mod.rs
│   │   ├── source_reference.rs
│   │   ├── publication.rs
│   │   ├── authority_reference.rs
│   │   ├── legal_basis_evidence.rs
│   │   ├── territorial_evidence.rs
│   │   ├── relationship_evidence.rs
│   │   ├── verification_status.rs
│   │   ├── licensing.rs
│   │   └── source_history.rs
│   │
│   ├── integrity/
│   │   ├── mod.rs
│   │   ├── canonical_representation.rs
│   │   ├── digest_reference.rs
│   │   ├── signature_envelope.rs
│   │   ├── manifest_validation.rs
│   │   ├── verifier.rs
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
│   │   └── reference_data_mapping.rs
│   │
│   ├── compatibility/
│   │   ├── mod.rs
│   │   ├── legacy_country_code.rs
│   │   ├── legacy_jurisdiction_string.rs
│   │   ├── legacy_authority_name.rs
│   │   ├── legacy_tax_reference.rs
│   │   ├── legacy_compliance_reference.rs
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
│   │   └── recovery.rs
│   │
│   └── diagnostics/
│       ├── mod.rs
│       ├── registry_health.rs
│       ├── coverage_report.rs
│       ├── relationship_consistency.rs
│       ├── temporal_consistency.rs
│       ├── unresolved_claims.rs
│       ├── integrity_status.rs
│       └── diagnostic.rs
│
├── data/
│   ├── README.md
│   │
│   ├── geographical/
│   │   ├── africa/
│   │   │   ├── northern_africa/
│   │   │   ├── western_africa/
│   │   │   ├── central_africa/
│   │   │   ├── eastern_africa/
│   │   │   └── southern_africa/
│   │   ├── asia/
│   │   │   ├── eastern_asia/
│   │   │   ├── southern_asia/
│   │   │   ├── central_asia/
│   │   │   ├── western_asia/
│   │   │   └── south_eastern_asia/
│   │   ├── europe/
│   │   │   ├── northern_europe/
│   │   │   ├── western_europe/
│   │   │   ├── eastern_europe/
│   │   │   └── southern_europe/
│   │   ├── north_america/
│   │   │   ├── northern_america/
│   │   │   ├── central_america/
│   │   │   └── caribbean/
│   │   ├── south_america/
│   │   ├── oceania/
│   │   │   ├── australia_and_new_zealand/
│   │   │   ├── melanesia/
│   │   │   ├── micronesia/
│   │   │   └── polynesia/
│   │   ├── antarctica/
│   │   └── transnational/
│   │
│   ├── countries/
│   ├── territories/
│   ├── administrative_divisions/
│   ├── authorities/
│   │   ├── governmental/
│   │   ├── regulatory/
│   │   ├── fiscal/
│   │   ├── monetary/
│   │   └── judicial/
│   ├── legal_systems/
│   ├── supranational/
│   ├── special_jurisdictions/
│   ├── customary/
│   ├── maritime/
│   ├── aviation/
│   ├── extraterritorial/
│   ├── functional_jurisdictions/
│   ├── regimes/
│   ├── relationships/
│   ├── treaties/
│   ├── recognition_claims/
│   ├── boundaries/
│   ├── historical/
│   ├── localisation/
│   │
│   ├── standards/
│   │   ├── iso_3166/
│   │   │   ├── countries/
│   │   │   ├── subdivisions/
│   │   │   └── formerly_used/
│   │   ├── un_m49/
│   │   ├── un_locode/
│   │   ├── national/
│   │   └── mappings/
│   │
│   ├── schemas/
│   ├── snapshots/
│   ├── manifests/
│   └── licenses/
│
├── docs/
│   ├── architecture/
│   ├── contracts/
│   ├── decisions/
│   ├── jurisdiction_model/
│   ├── authority_model/
│   ├── territorial_model/
│   ├── legal_systems/
│   ├── scope_resolution/
│   ├── disputed_jurisdictions/
│   ├── temporal_model/
│   ├── standards/
│   ├── data_governance/
│   ├── security/
│   ├── migration/
│   ├── verification/
│   └── file_specifications/
│
├── tests/
│   ├── identity/
│   ├── classification/
│   ├── countries/
│   ├── territories/
│   ├── administrative/
│   ├── authorities/
│   ├── legal_systems/
│   ├── supranational/
│   ├── special_jurisdictions/
│   ├── customary/
│   ├── maritime/
│   ├── aviation/
│   ├── extraterritorial/
│   ├── functional/
│   ├── relationships/
│   ├── scope/
│   ├── context/
│   ├── resolution/
│   ├── recognition/
│   ├── treaties/
│   ├── standards/
│   ├── temporal/
│   ├── historical/
│   ├── lifecycle/
│   ├── localisation/
│   ├── registry/
│   ├── custom/
│   ├── provenance/
│   ├── integrity/
│   ├── updates/
│   ├── recovery/
│   ├── compatibility/
│   ├── interoperability/
│   ├── completeness/
│   ├── concurrency/
│   ├── property/
│   ├── fuzz/
│   ├── offline/
│   ├── scale/
│   ├── integration/
│   └── fixtures/
│
└── benches/
    ├── jurisdiction_lookup.rs
    ├── authority_lookup.rs
    ├── relationship_traversal.rs
    ├── historical_resolution.rs
    ├── scope_matching.rs
    ├── registry_loading.rs
    └── concurrent_readers.rs
```

### 15.1 Data-driven architecture

Individual countries, provinces, authorities and jurisdictions shall ordinarily be reference-data records rather than separate Rust source files.

There shall not be a requirement to create:

```text
zimbabwe.rs
south_africa.rs
china.rs
india.rs
united_states.rs
```

Instead, jurisdiction definitions shall be loaded through validated, versioned schemas.

Source modules shall represent distinct reusable behaviour. Before implementation, overlapping modules in the proposed hierarchy must be consolidated wherever they would otherwise duplicate logic.

### 16\. Canonical jurisdiction identity

Every jurisdiction must have a permanent identity independent of its name, country code, political status or territorial changes.

| Identifier                 | Responsibility                   |
| -------------------------- | -------------------------------- |
| JurisdictionId             | Permanent jurisdiction identity  |
| JurisdictionDefinitionId   | Immutable definition revision    |
| CountryId                  | Country identity                 |
| TerritoryId                | Territorial identity             |
| AdministrativeDivisionId   | Administrative division identity |
| AuthorityId                | Authority identity               |
| LegalSystemId              | Legal-system identity            |
| RegimeId                   | Regulatory regime identity       |
| TreatyReferenceId          | Treaty reference identity        |
| JurisdictionRelationshipId | Versioned relationship identity  |
| RegistrySnapshotId         | Immutable registry snapshot      |

External identifiers such as ISO country codes must not serve as the sole permanent internal identity.

An external code can change, be withdrawn or be reassigned.

### 17\. Canonical jurisdiction definition

Illustrative proposed Rust contract:

```rust
pub struct JurisdictionDefinition {
    pub jurisdiction_id: JurisdictionId,
    pub definition_id: JurisdictionDefinitionId,

    pub names: JurisdictionNames,
    pub classifications: Vec<ClassificationReference>,

    pub territories: Vec<TerritoryReference>,
    pub authorities: Vec<AuthorityReference>,
    pub legal_systems: Vec<LegalSystemReference>,

    pub scopes: Vec<JurisdictionScope>,
    pub relationships: Vec<JurisdictionRelationship>,

    pub external_identifiers: Vec<ExternalIdentifier>,
    pub recognition_claims: Vec<RecognitionClaimReference>,

    pub effective_period: EffectivePeriod,
    pub status: JurisdictionStatus,

    pub provenance: DefinitionProvenance,
    pub extensions: JurisdictionExtensions,
}
```

This structure shall not contain tax percentages, financial balances, accounting journal entries, personal identity records or regulatory enforcement decisions.

### 18\. Jurisdiction namespaces

The architecture shall support independently administered namespaces.

```text
international/
national/
subnational/
regional/
supranational/
historical/
customary/
functional/
organisation/
private/
custom/
```

Custom namespaces must not imply public legal authority.

An organisation may create a private administrative classification for its internal operations, but it cannot establish a legally recognised national jurisdiction simply by registering a definition in Vimbai.

### 19\. International standards

| Standard                          | Intended integration                                    |
| --------------------------------- | ------------------------------------------------------- |
| ISO 3166-1                        | Country and territory codes                             |
| ISO 3166-2                        | Principal country subdivision codes                     |
| ISO 3166-3                        | Formerly used country names and codes                   |
| UN M49                            | Statistical country, area and regional classifications  |
| UN/LOCODE                         | Trade and transport location references                 |
| ISO 17442                         | LEI interoperability references                         |
| ISO 8601                          | Temporal interoperability through shared date contracts |
| BCP 47                            | Language and localisation references                    |
| IANA Time Zone Database           | Jurisdiction-associated time-zone references            |
| National administrative standards | Official subdivision and administrative codes           |
| National authority registries     | Government and regulatory authority references          |

Jurisdiction shall not duplicate the complete LEI registry, time-zone engine, language registry or geographical information system.

It shall consume or reference those standards through appropriate integration contracts.

### 20\. Jurisdiction relationship graph

A single hierarchy is insufficient.

The crate must support relationships such as:

| Relationship    | Meaning                                   |
| --------------- | ----------------------------------------- |
| Contains        | Territorial or administrative containment |
| Administers     | Authority administers a territory         |
| Delegates to    | Authority delegates defined powers        |
| Member of       | Membership in a regional institution      |
| Overlaps        | Scopes overlap                            |
| Recognises      | Source-attributed recognition             |
| Claims          | Source-attributed jurisdictional claim    |
| Succeeds        | Historical succession                     |
| Precedes        | Historical predecessor                    |
| Associated with | Documented association                    |
| Applies within  | Functional jurisdictional scope           |
| Excludes        | Explicit scope exception                  |

Different jurisdictional relationships may overlap without representing the same type of authority.

Cycle prevention must apply to relationships that are inherently hierarchical.

Other relationships may legitimately be reciprocal or cyclic.

### 21\. Legal systems

The crate shall represent documented legal-system classifications, including common law, civil law, customary law, religious law, mixed legal systems, statutory arrangements and treaty-based legal systems.

A jurisdiction may have multiple legal traditions or systems applicable to different subjects.

The architecture shall not assume that every matter within a jurisdiction is governed by one legal system.

The crate shall preserve references to applicable legal frameworks without implementing an independent legal reasoning engine.

### 22\. Regulatory authorities

The registry shall identify documented authorities across all supported jurisdictions.

| Authority category          | Example responsibility         |
| --------------------------- | ------------------------------ |
| Central banks               | Monetary and banking authority |
| Revenue authorities         | Tax administration             |
| Customs authorities         | Customs administration         |
| Securities regulators       | Capital-market supervision     |
| Insurance regulators        | Insurance supervision          |
| Pension regulators          | Pension supervision            |
| Competition authorities     | Competition oversight          |
| Data protection authorities | Privacy oversight              |
| Environmental authorities   | Environmental regulation       |
| Labour authorities          | Employment oversight           |
| Corporate registrars        | Organisation registration      |
| Standards authorities       | National standards             |
| Courts                      | Judicial authority             |
| Tribunals                   | Specialist adjudication        |
| Municipal authorities       | Local administration           |

Authority definitions shall include identity, jurisdiction, mandate references, functional scope, legal basis, effective dates, predecessor and successor relationships, and provenance.

Actual organisation identity and account ownership remain with their appropriate domains.

### 23\. Tax jurisdictions

The Jurisdiction crate shall provide the reference infrastructure needed by Taxation.

It shall represent national tax jurisdictions, subnational tax jurisdictions, municipal taxation areas, special tax districts, customs taxation areas, tax treaty references and relevant revenue authorities.

It shall not implement:

* Income tax rates.

* Corporate tax rates.

* VAT or GST calculations.

* Capital gains calculations.

* Withholding tax calculations.

* Transfer pricing.

* Tax credits and exemptions.

* Tax returns.

* Tax liabilities.

* Tax residency determination.

Those responsibilities belong to Taxation and related components.

### 23.1 Proposed integration

```rust
pub struct TaxJurisdictionReference {
    pub jurisdiction: JurisdictionId,
    pub authority: Option<AuthorityId>,
    pub regime: Option<RegimeId>,
    pub definition: JurisdictionDefinitionId,
}
```

The Taxation domain may associate its own authoritative rules with this reference.

Unknown jurisdictions must never silently inherit a default national tax rate.

### 24\. Customs jurisdictions

A customs territory may differ from a country's geographical territory.

The crate shall support customs territories, customs unions, free ports, bonded areas, special customs zones, applicable customs authorities and trade agreement references.

The crate shall not calculate customs duties, classify physical commodities independently of Commodities, calculate import VAT or perform customs clearance.

### 25\. Monetary jurisdictions

The jurisdiction infrastructure shall identify monetary authorities and jurisdictional scopes.

The Currency crate shall own currency definitions, legal-tender currency relationships, currency lifecycle, minor units, cash rounding and monetary denomination metadata.

The relationship must accommodate:

| Arrangement                                                | Required support |
| ---------------------------------------------------------- | ---------------- |
| One jurisdiction using one currency                        | Yes              |
| One jurisdiction using multiple currencies                 | Yes              |
| Multiple jurisdictions sharing one currency                | Yes              |
| Currency issued outside the jurisdiction where used        | Yes              |
| Monetary unions                                            | Yes              |
| Historical currency changes                                | Yes              |
| Foreign currencies accepted commercially                   | Yes              |
| Distinction between legal tender and commercial acceptance | Yes              |

Jurisdiction must not derive an organisation's accounting currency solely from its country of incorporation.

### 26\. Financial jurisdictions

The crate shall represent the jurisdictional references required by financial instruments, banking, investment, securities, insurance and pension-related components.

For example, a bond may have:

| Attribute                 | Jurisdictional reference |
| ------------------------- | ------------------------ |
| Issuer incorporation      | Jurisdiction A           |
| Governing law             | Jurisdiction B           |
| Listing venue             | Jurisdiction C           |
| Custodian location        | Jurisdiction D           |
| Investor residence        | Jurisdiction E           |
| Settlement infrastructure | Jurisdiction F           |

These may all differ.

Financial Instruments shall own the bond definition and contractual terms.

Jurisdiction shall resolve and validate the jurisdictional references.

### 27\. Jurisdictional context

A person or organisation must not be restricted to one jurisdiction field.

Vimbai must support distinct jurisdictional contexts.

| Context                 | Meaning                                    |
| ----------------------- | ------------------------------------------ |
| Citizenship             | Citizenship jurisdiction                   |
| Residence               | Place of residence                         |
| Domicile                | Applicable domicile reference              |
| Tax residency           | Taxation-domain determination              |
| Incorporation           | Legal registration jurisdiction            |
| Establishment           | Business establishment reference           |
| Operations              | Where activities occur                     |
| Asset location          | Location of an asset                       |
| Transaction location    | Location associated with an economic event |
| Service location        | Where a service is supplied or received    |
| Delivery location       | Physical delivery reference                |
| Governing law           | Applicable contractual law reference       |
| Legal venue             | Dispute-resolution venue                   |
| Data location           | Location of data infrastructure            |
| Regulatory jurisdiction | Relevant regulatory authority scope        |

The crate shall validate and resolve supplied jurisdiction references. It must not collect or maintain the underlying personal and organisational records.

### 28\. Multiple-jurisdiction transaction example

Consider an illustrative multinational business transaction.

### Cross-border commodity purchase

Hypothetical transaction illustrating distinct geographical, contractual, monetary and data-location contexts.

Vimbai must not assume that the transaction is governed exclusively by Zimbabwean, South African or any other single jurisdiction.

The relevant domains must evaluate their own applicable rules using the jurisdictional context.

### 29\. Jurisdiction resolution engine

The resolution engine shall resolve identities and produce candidate jurisdictional scopes from supplied reference information.

```rust
pub trait JurisdictionResolver {
    fn resolve(
        &self,
        request: &JurisdictionResolutionRequest,
    ) -> Result<
        JurisdictionResolution,
        JurisdictionError,
    >;
}
```

### 29.1 Resolution outcomes

| Outcome               | Meaning                                        |
| --------------------- | ---------------------------------------------- |
| Resolved              | Canonical reference established                |
| Multiple candidates   | Several valid possibilities                    |
| Overlapping scopes    | Multiple jurisdictional scopes overlap         |
| Ambiguous             | Insufficient information to select a reference |
| Conflicting claims    | Authoritative sources contain competing claims |
| Unknown               | Reference unavailable                          |
| Historical only       | Reference applies to a previous period         |
| Insufficient evidence | Required evidence missing                      |
| Not applicable        | Requested reference scope does not apply       |

The engine must not force a single jurisdiction where multiple valid jurisdictional scopes exist.

### 29.2 Legal applicability boundary

Jurisdiction resolution shall not constitute a final legal opinion.

For example, matching a transaction to a tax jurisdiction's geographical scope does not establish that the transaction is taxable there.

Taxation shall determine tax applicability using its own authoritative rules and evidence.

### 30\. Disputed territories and recognition

The architecture must preserve competing claims without silently converting them into one universal political position.

Illustrative model:

```rust
pub struct RecognitionClaim {
    pub claimant: AuthorityReference,
    pub subject: TerritoryReference,
    pub position: RecognitionPosition,
    pub effective_period: EffectivePeriod,
    pub provenance: ClaimProvenance,
}
```

The registry shall distinguish territorial claims, effective administration, international recognition, legal assertions, historical claims and source-specific classifications.

Different authoritative sources may legitimately describe the same territory differently.

These differences must be represented explicitly.

A registry conflict must not automatically prevent legitimate source-attributed competing claims from being stored.

### 31\. Historical and temporal jurisdiction architecture

Jurisdictional information changes over time.

Examples include country renaming, territorial boundary changes, administrative restructuring, authority replacement, political succession, dissolution of states, treaty withdrawal and establishment of special economic zones.

### 31.1 Temporal dimensions

| Temporal dimension | Meaning                                     |
| ------------------ | ------------------------------------------- |
| Effective time     | When the definition or relationship applies |
| Publication time   | When the source published it                |
| Knowledge time     | When Vimbai obtained the information        |
| Recording time     | When the registry recorded the revision     |
| Withdrawal time    | When the definition ceased to apply         |

The architecture must support bitemporal queries.

This allows Vimbai to answer both:

* What jurisdictional information applied on a particular historical date?

* What jurisdictional information was known to Vimbai at that time?

Historical records must remain interpretable even when new information becomes available.

### 32\. Historical jurisdiction example

### Historical territorial references

* Southern Rhodesia

    Historical territorial and administrative references.

* Rhodesia

    Historical political and territorial claims, requiring source-specific representation.

* Zimbabwe Rhodesia

    Historical transitional references.

* Zimbabwe

    Independent state established in 1980.

Illustrative historical sequence, not a complete legal chronology or an assertion that every historical entity had equivalent recognition.

Historical jurisdiction definitions must not be deleted when new definitions replace them.

Vimbai shall preserve predecessor and successor relationships with appropriate provenance.

### 33\. Treaty and international agreement references

The crate shall represent reference information concerning treaties and international agreements.

| Attribute               | Requirement                |
| ----------------------- | -------------------------- |
| Treaty identity         | Stable reference           |
| Official name           | Versioned names            |
| Parties                 | Jurisdiction references    |
| Signature date          | Where documented           |
| Ratification status     | Party-specific status      |
| Entry into force        | Applicable effective dates |
| Territorial application | Explicit scope             |
| Reservations            | Authoritative references   |
| Withdrawal              | Historical status          |
| Amendments              | Versioned references       |
| Provenance              | Authoritative source       |

The crate must not interpret complete treaty provisions or calculate treaty-based tax benefits.

Those responsibilities belong to the relevant consuming domains.

### 34\. Geographical and boundary information

Jurisdiction may maintain references to geographical boundaries and spatial datasets.

It shall support versioned geometry references, territorial boundaries, overlapping geographical claims, administrative boundaries and geographical containment.

It must not implement a complete mapping platform or duplicate a general-purpose geographical information system.

Boundary resolution must preserve the dataset edition, source perspective, applicable date and uncertainty.

Geographical coordinates alone must not be treated as conclusive proof of residence, citizenship, domicile or legal jurisdiction.

### 35\. Time zones and calendars

Jurisdictions may have multiple time zones and different public holidays, business calendars and fiscal arrangements.

The Jurisdiction crate shall provide references to applicable time-zone and calendar definitions.

It shall not implement calendar arithmetic, time-zone transitions, financial day-count conventions or accounting period management.

The existing `common/src/dates.rs` and any future Calendar foundation shall own those computational responsibilities.

### 36\. Accounting standards and jurisdiction

Jurisdictions may adopt, modify or require different accounting frameworks.

Vimbai must accommodate IFRS, IFRS for SMEs, IPSAS, national GAAP, applicable Islamic accounting frameworks and other documented frameworks.

However, jurisdiction alone must not determine the applicable accounting framework.

The determination may also depend on entity type, public accountability, listing status, sector, reporting purpose and applicable legislation.

The Accounting domain shall own recognition, measurement, presentation, disclosure and accounting-framework selection.

Jurisdiction shall supply relevant jurisdiction and authority references.

### 37\. Integration with Ledger Core

The Jurisdiction crate must never maintain an independent ledger.

It shall not implement:

| Ledger responsibility          | Ownership                                  |
| ------------------------------ | ------------------------------------------ |
| Double-entry validation        | Ledger Core                                |
| Journal balancing              | Ledger Core                                |
| Financial recording invariants | Ledger Core                                |
| Ledger hash chains             | Ledger Core                                |
| Reversal validation            | Ledger Core                                |
| Transaction durability         | Existing ledger and storage infrastructure |
| Idempotent financial posting   | Existing ledger services                   |
| Financial balances             | Ledger and accounting components           |

Jurisdictional references may accompany financial records through authorised transaction metadata.

They must not modify the mathematical rules governing debit and credit movements.

### 37.1 Historical transaction preservation

A financial transaction may retain:

```text
Transaction identifier
Jurisdiction identifier
Jurisdiction definition revision
Registry snapshot identifier
Applicable rule reference
Effective date
Supporting evidence reference
```

The financial record shall remain associated with the jurisdictional information used when it was processed.

A later jurisdictional update must not silently rewrite historical financial records.

### 38\. Integration with Tenancy

The verified `platform/tenancy/src/organisation.rs` establishes organisations as tenants that own books.

The Jurisdiction crate must not change this ownership architecture.

An organisation may have multiple jurisdictional associations, including incorporation, headquarters, branches, establishments, operating territories and regulatory relationships.

Tenancy and relevant organisation-management components shall own those actual associations.

Jurisdiction shall supply canonical references.

An organisation operating in multiple countries must not require duplicate tenant identities merely because it operates across several jurisdictions.

### 39\. Integration with Security, RBAC and ABAC

Jurisdictional information may be consumed by security policies concerning geographical access restrictions, data residency, cross-border data transfers, regional resource restrictions and regulatory obligations.

However, the Jurisdiction crate must not grant or deny access.

* Identity and application infrastructure obtain relevant context evidence.

* Jurisdiction resolves and validates jurisdiction references.

* RBAC and ABAC provide authoritative permission and attribute information.

* Security evaluates the applicable policy.

* The enforcement layer permits, denies or otherwise handles the request.

Client-supplied jurisdiction information must not be accepted as authoritative security evidence merely because the jurisdiction exists in the registry.

### 40\. Integration with Compliance

The verified Compliance implementation maintains company-specific regulation records.

The proposed integration shall replace ambiguous jurisdiction strings with canonical references while preserving compliance-domain ownership.

| Jurisdiction provides        | Compliance provides               |
| ---------------------------- | --------------------------------- |
| Jurisdiction identity        | Applicable regulatory obligations |
| Authority reference          | Compliance assessment             |
| Legal framework reference    | Compliance status                 |
| Regime reference             | Risk assessment                   |
| Effective jurisdiction scope | Compliance monitoring             |
| Historical jurisdiction data | Regulatory reporting              |
| Provenance                   | Evidence evaluation               |

The Jurisdiction crate must not determine that an organisation is compliant merely because no applicable regulations were found.

An absence of evidence must remain distinguishable from evidence of compliance.

### 41\. Data sovereignty and privacy

Vimbai's offline-first and self-hosted architecture requires explicit separation between geographical location, jurisdictional scope and data-control responsibilities.

The jurisdiction infrastructure shall support references concerning:

* Data storage location.

* Data processing location.

* Organisation establishment.

* Data controller and processor jurisdictions.

* Relevant data protection authorities.

* Cross-border processing contexts.

* Applicable territorial scope references.

The Compliance and Security components shall determine and enforce actual data-protection obligations.

The Jurisdiction crate shall not independently transmit personal location information to external services.

### 42\. Integration with Currency, Financial Instruments, Units and Commodities

| Foundation            | Jurisdiction integration                                                        |
| --------------------- | ------------------------------------------------------------------------------- |
| Currency              | Issuing authorities, monetary jurisdictions and legal-tender references         |
| Financial Instruments | Issuer, governing-law, listing and regulatory jurisdiction references           |
| Units                 | National measurement-system and metrology-authority references                  |
| Commodities           | Origin, customs, geographical indication and regulatory jurisdiction references |
| Money                 | No jurisdiction-dependent arithmetic implementation                             |
| Ledger Core           | Stable jurisdictional metadata references where appropriate                     |

The dependency direction should ordinarily be from consuming foundations towards Jurisdiction.

Jurisdiction must not import those foundations merely to maintain their own jurisdictional relationships.

### 43\. Integration with Vimbai Intelligence

Vimbai Intelligence may use deterministic jurisdictional validation to identify inconsistencies.

| Detection                   | Example                                                     |
| --------------------------- | ----------------------------------------------------------- |
| Unknown jurisdiction        | Unrecognised legacy country code                            |
| Ambiguous jurisdiction      | Several territories share a name                            |
| Historical mismatch         | Withdrawn jurisdiction code used without historical context |
| Authority mismatch          | Regulatory authority associated with an incompatible scope  |
| Tax reference mismatch      | Tax rule references an unrelated jurisdiction               |
| Currency inconsistency      | Unsupported assumption about legal tender                   |
| Territorial inconsistency   | Conflicting administrative relationships                    |
| Treaty inconsistency        | Treaty participation outside its effective period           |
| Data-location inconsistency | Hosting location differs from declared location             |
| Missing evidence            | Unverified residence or establishment claim                 |

The Jurisdiction crate provides structured facts, validation results and evidence references.

Intelligence shall own broader interpretation and recommendations.

### 44\. Integration with OCR and multimodal infrastructure

OCR and multimodal components may extract jurisdiction information from invoices, passports, incorporation certificates, tax documents, customs declarations, contracts, regulatory notices and historical records.

For example:

```text
Country: Zimbabwe
Province: Harare
Tax authority: ZIMRA
Currency: USD
```

Jurisdiction shall resolve the country, administrative division and authority references.

Currency shall resolve USD.

The relevant document and identity components shall validate the underlying document.

OCR confidence must remain separate from authoritative jurisdictional evidence.

### 45\. Worldwide reference-data governance

Potential reference-data authorities include:

| Source                             | Intended data                              |
| ---------------------------------- | ------------------------------------------ |
| ISO maintenance sources            | Country and subdivision identifiers        |
| United Nations Statistics Division | Statistical geographical classifications   |
| United Nations treaty sources      | Treaty participation references            |
| National governments               | Official jurisdiction definitions          |
| National gazettes                  | Administrative and legal changes           |
| National statistical authorities   | Administrative geography                   |
| Central banks                      | Monetary authority references              |
| Revenue authorities                | Tax jurisdiction references                |
| Customs authorities                | Customs territory references               |
| Financial regulators               | Regulatory authority scopes                |
| Regional institutions              | Membership and institutional relationships |
| Historical archives                | Former jurisdiction definitions            |
| Authorised geographical datasets   | Territorial boundary references            |

Every imported authoritative record must retain its source, publication date, effective period, verification status and applicable licensing information.

Vimbai shall not redistribute restricted reference datasets without appropriate rights.

### 46\. Registry architecture

The jurisdiction registry shall support multiple independent layers.

| Registry layer  | Responsibility                                  |
| --------------- | ----------------------------------------------- |
| Global baseline | Common international jurisdiction definitions   |
| International   | International standards and treaty references   |
| National        | National jurisdiction and authority definitions |
| Regional        | Subnational and regional definitions            |
| Functional      | Tax, customs and other functional jurisdictions |
| Historical      | Previous jurisdiction definitions               |
| Local           | Device-local reference additions                |
| Organisation    | Organisation-specific administrative overlays   |
| Federated       | Independently administered registry packages    |

A self-hosted Vimbai deployment must not depend on a central Vimbai service to resolve its locally available jurisdiction information.

### 47\. Public registry interface

Illustrative proposed contract:

```rust
pub trait JurisdictionRegistry {
    fn jurisdiction(
        &self,
        id: &JurisdictionId,
        query: &TemporalQuery,
    ) -> Result<
        JurisdictionDefinitionRef,
        JurisdictionError,
    >;

    fn resolve(
        &self,
        request: &JurisdictionResolutionRequest,
    ) -> Result<
        JurisdictionResolution,
        JurisdictionError,
    >;

    fn authorities(
        &self,
        query: &AuthorityQuery,
    ) -> Result<
        AuthoritySearchResult,
        JurisdictionError,
    >;

    fn relationships(
        &self,
        query: &RelationshipQuery,
    ) -> Result<
        RelationshipSearchResult,
        JurisdictionError,
    >;

    fn snapshot_id(
        &self,
    ) -> &RegistrySnapshotId;
}
```

The interface shall remain independent of database technology, network transport and deployment topology.

### 48\. Offline-first operation

| Operation                                     | Internet required?                          |
| --------------------------------------------- | ------------------------------------------- |
| Resolve locally available countries           | No                                          |
| Resolve administrative divisions              | No                                          |
| Resolve jurisdiction identifiers              | No                                          |
| Resolve available authorities                 | No                                          |
| Search historical definitions                 | No                                          |
| Validate jurisdiction relationships           | No                                          |
| Resolve local custom references               | No                                          |
| Validate locally available registry integrity | No                                          |
| Import a local registry package               | No                                          |
| Retrieve newly published external information | Yes, unless supplied through offline import |

Offline operation must preserve the distinction between locally verified reference data and information whose freshness cannot currently be established.

### 49\. Authenticated registry updates

* Obtain authorised jurisdiction reference data.

* Verify provenance and redistribution rights.

* Validate the versioned import schema.

* Resolve canonical identities and external codes.

* Validate authority, territorial and historical relationships.

* Preserve legitimate competing claims and detect malformed conflicts.

* Construct an immutable candidate registry snapshot.

* Verify integrity and consumer compatibility.

* Activate using the existing storage transaction infrastructure.

* Retain previous snapshots and recovery evidence.

A failed update must not corrupt the active registry.

The crate shall reuse approved cryptographic, persistence and synchronisation infrastructure rather than implement competing systems.

### 50\. Security and resilience

| Threat                             | Required protection                    |
| ---------------------------------- | -------------------------------------- |
| Jurisdiction identity substitution | Canonical identity validation          |
| Forged authority definitions       | Source and authority verification      |
| Territorial data manipulation      | Versioned authenticated datasets       |
| Historical revision tampering      | Immutable definition revisions         |
| Malicious registry packages        | Authenticated import validation        |
| Cross-organisation contamination   | Namespace isolation                    |
| False jurisdiction claims          | Source-attributed evidence             |
| Malicious scope expressions        | Restricted declarative schemas         |
| Registry downgrade                 | Explicit rollback and version policy   |
| Excessive resource consumption     | Configurable computational budgets     |
| Unauthorised modifications         | Existing access-control infrastructure |
| Personal location exposure         | Data minimisation                      |
| Failed registry activation         | Atomic activation and recovery         |
| Untrusted client context           | Evidence-aware validation              |

All crate-owned Rust code shall enforce:

```rust
#![forbid(unsafe_code)]
```

The crate must not duplicate authentication, cryptographic algorithms, RBAC, ABAC or ledger security.

### 51\. Scalability and concurrency

The crate must scale from an offline mobile device to distributed multinational and government deployments.

| Requirement             | Proposed architecture                     |
| ----------------------- | ----------------------------------------- |
| Jurisdiction lookup     | Indexed canonical identity                |
| Country-code resolution | Versioned code indexes                    |
| Name search             | Normalised multilingual indexes           |
| Authority lookup        | Authority and scope indexes               |
| Historical resolution   | Temporal indexes                          |
| Relationship traversal  | Indexed graph relationships               |
| Concurrent readers      | Immutable snapshots                       |
| Registry updates        | Atomic snapshot activation                |
| Large datasets          | Streaming and paginated access            |
| Private overlays        | Namespace-scoped resolution               |
| Memory constraints      | Resource-aware dataset loading            |
| Distributed deployments | Existing synchronisation infrastructure   |
| Failure isolation       | Independently validated registry packages |

There shall be no arbitrary hardcoded limit on countries, territories, authorities, administrative levels, historical revisions or jurisdictional relationships.

Configurable resource budgets must still protect the system against excessive memory use, malicious graph traversal and unbounded processing.

### 52\. Error architecture

```text
JurisdictionError
├── UnknownJurisdiction
├── UnknownCountry
├── UnknownTerritory
├── UnknownAuthority
├── UnknownLegalSystem
├── UnknownRegime
├── UnknownTreaty
├── UnknownAdministrativeDivision
├── UnknownExternalCode
├── AmbiguousJurisdiction
├── AmbiguousCountryName
├── AmbiguousAuthority
├── AmbiguousTerritory
├── InvalidIdentifier
├── IdentityCollision
├── NamespaceConflict
├── InvalidDefinition
├── InvalidClassification
├── InvalidTerritorialScope
├── InvalidAuthorityScope
├── InvalidLegalSystemReference
├── InvalidRelationship
├── HierarchyCycle
├── InvalidTemporalPeriod
├── InvalidHistoricalReference
├── InvalidTreatyReference
├── InvalidRecognitionClaim
├── UnsupportedClassificationMapping
├── ConflictingJurisdictionClaims
├── InsufficientEvidence
├── MissingJurisdictionContext
├── UnsupportedSchema
├── UnsupportedExtension
├── DefinitionNotFound
├── SnapshotNotFound
├── UntrustedSource
├── IntegrityFailure
├── SignatureVerificationFailure
├── RegistryUpdateRejected
├── ResourceBudgetExceeded
└── CompatibilityFailure
```

Errors shall be typed, machine-readable, localisable and reproducible where required.

Unknown jurisdictions must never silently resolve to a default country.

### 53\. Migration of existing jurisdiction strings

The current Taxation and Compliance implementations use textual jurisdiction references.

These must be migrated carefully.

### 53.1 Illustrative legacy mappings

| Legacy input | Resolution                                               |
| ------------ | -------------------------------------------------------- |
| Zimbabwe     | Resolve canonical Zimbabwe country reference             |
| ZW           | Resolve through applicable ISO mapping                   |
| ZWE          | Resolve through applicable ISO mapping                   |
| Harare       | Resolve administrative reference with sufficient context |
| EU           | Resolve the applicable supranational reference           |
| Congo        | Ambiguous without additional context                     |
| Georgia      | Potentially ambiguous                                    |
| Unknown      | Preserve unresolved status                               |
| Empty string | Missing reference                                        |

The migration must preserve the original value and evidence.

It must not automatically resolve ambiguous historical data using modern geographical assumptions.

### 53.2 Migration sequence

| Phase | Required work                                              |
| ----- | ---------------------------------------------------------- |
| M1    | Complete repository-wide jurisdiction consumer discovery   |
| M2    | Complete governance and architectural reconciliation       |
| M3    | Identify existing country and jurisdiction representations |
| M4    | Establish canonical identity contracts                     |
| M5    | Implement country and territory definitions                |
| M6    | Implement authority references                             |
| M7    | Implement administrative relationships                     |
| M8    | Implement legal-system references                          |
| M9    | Implement international code mappings                      |
| M10   | Implement historical and temporal contracts                |
| M11   | Implement functional jurisdiction references               |
| M12   | Establish baseline authoritative registry                  |
| M13   | Implement scope resolution                                 |
| M14   | Implement provenance and authenticated updates             |
| M15   | Establish legacy string mappings                           |
| M16   | Integrate Taxation                                         |
| M17   | Integrate Compliance                                       |
| M18   | Integrate Tenancy                                          |
| M19   | Integrate Currency                                         |
| M20   | Integrate Financial Instruments                            |
| M21   | Integrate Units and Commodities                            |
| M22   | Integrate Security                                         |
| M23   | Integrate Accounting                                       |
| M24   | Verify Ledger Core non-duplication                         |
| M25   | Reconcile API, persistence and application consumers       |
| M26   | Remove superseded duplicate reference implementations      |
| M27   | Complete independent readiness verification                |

### 54\. Integration with all Vimbai Books

| Book                       | Jurisdiction-related capabilities                                   |
| -------------------------- | ------------------------------------------------------------------- |
| Personal                   | Residence, citizenship and applicable financial contexts            |
| Household                  | Household location and cross-border economic activity               |
| Community                  | Members and operations across multiple jurisdictions                |
| Sole Trader                | Registration, operations, taxation and trade references             |
| Company                    | Incorporation, branches, subsidiaries and multinational operations  |
| Government                 | Administrative divisions, public authorities and territorial scopes |
| Financial Institution      | Regulatory, monetary and financial jurisdiction references          |
| International Organisation | Treaty-based and multinational jurisdictional contexts              |
| Future books               | Extensible jurisdictional reference contracts                       |

Adding a new book must not require rewriting the Jurisdiction crate.

Basic jurisdiction recognition shall remain available independently of subscription tiers.

### 55\. Continuous accounting integration

Jurisdictional resolution must support Vimbai's continuous accounting architecture.

When a transaction is entered, the applicable components shall resolve jurisdictional references, determine relevant rules, calculate required amounts, perform accounting recognition and commit the financial transaction through the existing ledger architecture.

* Economic transaction received.

* Jurisdictional context resolved.

* Applicable domain rules evaluated.

* Exact monetary calculations performed.

* Accounting treatment determined.

* Financial transaction validated and committed.

* Reports updated using the committed information.

Users must not need to wait for month-end or year-end merely to obtain jurisdiction-related financial information already available from committed transactions.

The Jurisdiction crate shall not itself generate financial statements.

### 56\. Testing and verification

### 56.1 Fundamental invariants

| Invariant                | Requirement                                                 |
| ------------------------ | ----------------------------------------------------------- |
| Identity                 | Permanent canonical references                              |
| Temporal correctness     | Effective-dated definitions                                 |
| Historical integrity     | Previous revisions remain recoverable                       |
| Authority correctness    | Authority scope is explicit                                 |
| Territorial correctness  | Territory and jurisdiction remain distinct                  |
| Relationship correctness | Valid relationship semantics                                |
| Neutrality               | Competing claims retain source attribution                  |
| Determinism              | Same inputs and snapshot produce reproducible results       |
| Provenance               | Authoritative records have traceable sources                |
| Isolation                | Private overlays cannot overwrite authoritative definitions |
| Offline operation        | Local reference resolution requires no network              |
| Security                 | Untrusted reference data cannot execute arbitrary code      |

### 56.2 Verification suites

| Test suite            | Required verification                       |
| --------------------- | ------------------------------------------- |
| Identity              | Uniqueness and stable references            |
| Countries             | Country definitions and code mappings       |
| Territories           | Territorial relationships                   |
| Administrative        | Arbitrary-depth administrative structures   |
| Authorities           | Authority identity and scope                |
| Legal systems         | Valid reference relationships               |
| Supranational         | Membership and delegated competence         |
| Special jurisdictions | Distinct functional and geographical scopes |
| Historical            | Previous definitions and succession         |
| Temporal              | Effective-time and knowledge-time queries   |
| Recognition           | Competing claims                            |
| Treaties              | Party-specific participation periods        |
| Scope resolution      | Candidate matching and ambiguity            |
| Localisation          | Names, aliases and writing systems          |
| Registry              | Snapshot consistency                        |
| Security              | Malicious imports and forged data           |
| Concurrency           | Consistent concurrent readers               |
| Recovery              | Failed update recovery                      |
| Offline               | Network-independent operation               |
| Compatibility         | Legacy jurisdiction strings                 |
| Property testing      | Fundamental invariants                      |
| Fuzz testing          | Parser and graph-input resilience           |
| Scale                 | Large reference datasets                    |
| Integration           | Existing Vimbai consumers                   |

### 57\. Acceptance targets

| Metric                                                | Target |
| ----------------------------------------------------- | ------ |
| Approved ISO 3166-1 coverage                          | 100%   |
| Approved ISO 3166-2 coverage                          | 100%   |
| Approved ISO 3166-3 coverage                          | 100%   |
| Approved UN M49 coverage                              | 100%   |
| Approved baseline jurisdiction coverage               | 100%   |
| Approved historical revision preservation             | 100%   |
| Provenance for authoritative definitions              | 100%   |
| Duplicate canonical identities                        | 0      |
| Silent jurisdiction substitutions                     | 0      |
| Unattributed territorial claims in authoritative data | 0      |
| Invalid hierarchical cycles                           | 0      |
| Unauthorised namespace overwrites                     | 0      |
| Unsafe crate-owned Rust                               | 0      |
| Duplicate tax calculation engines                     | 0      |
| Duplicate compliance engines                          | 0      |
| Duplicate Ledger Core implementations                 | 0      |
| Arbitrary hardcoded jurisdiction-count limits         | 0      |

Absolute completeness across every undocumented historical, customary or local jurisdiction cannot be guaranteed.

Coverage must be measured against identified authoritative datasets, while the architecture remains open to continuous expansion.

### 58\. Documentation standards

Every source file shall have an individual design contract reconciled with the repository's engineering constitution.

| Section             | Required information                    |
| ------------------- | --------------------------------------- |
| PURPOSE             | Reason for existence                    |
| STATUS              | Design and implementation readiness     |
| SCOPE               | Owned responsibilities                  |
| NON_SCOPE           | Explicit exclusions                     |
| PUBLIC_CONTRACTS    | Types and interfaces                    |
| DEPENDENCIES        | Permitted dependency direction          |
| INVARIANTS          | Mandatory correctness properties        |
| DATA_MODEL          | Canonical representation                |
| TEMPORAL_SEMANTICS  | Historical and effective-date behaviour |
| ERROR_SEMANTICS     | Failure behaviour                       |
| SECURITY            | Trust boundaries and threats            |
| PRIVACY             | Personal-information boundaries         |
| CONCURRENCY         | Snapshot consistency                    |
| RESOURCE_MANAGEMENT | Computational requirements              |
| COMPATIBILITY       | Existing and future consumers           |
| VERIFICATION        | Required test evidence                  |
| ACCEPTANCE_CRITERIA | Completion requirements                 |
| FREEZE_CRITERIA     | Interface stability requirements        |

Empty modules, fabricated legal definitions, unverified jurisdictional data and placeholder implementations shall not satisfy acceptance requirements.

### 59\. D4 design readiness

The Jurisdiction crate shall achieve D4 only after the following requirements have been independently established.

### Jurisdiction design acceptance checklist

0/35

Complete repository and governance reconciliation

Verify all jurisdiction-related consumers

Canonical jurisdiction identity contracts

Country and territory definitions

Administrative hierarchy contracts

Authority identity and scope contracts

Legal-system references

Supranational relationships

Special jurisdiction definitions

Customary jurisdiction references

Maritime and extraterritorial references

Functional jurisdiction contracts

International standards mappings

Territorial claim and recognition model

Treaty reference contracts

Historical and bitemporal model

Jurisdiction resolution contracts

Registry and namespace architecture

Authoritative source inventory

Dataset licensing verification

Security and threat model

Offline and recovery contracts

Currency integration

Financial Instruments integration

Units and Commodities integration

Taxation migration contracts

Compliance migration contracts

Tenancy integration

Security integration

Accounting integration

Ledger Core non-duplication

Acyclic dependency graph

Complete individual file specifications

Complete verification specifications

Independent D4 assessment

Acceptance criteria for future verification, not a claim that implementation or D4 certification has been completed.

### 60\. Expanded common architecture

Following the five specialist foundation designs discussed so far, the proposed common directory shall become:

```text
rust/crates/common/
│
├── Cargo.toml
│
├── currency/
│   ├── Cargo.toml
│   ├── CURRENCY-DESIGN.md
│   ├── src/
│   ├── data/
│   └── tests/
│
├── financial_instruments/
│   ├── Cargo.toml
│   ├── FINANCIAL-INSTRUMENTS.md
│   ├── src/
│   ├── data/
│   └── tests/
│
├── units/
│   ├── Cargo.toml
│   ├── UNITS-DESIGN.md
│   ├── src/
│   ├── data/
│   └── tests/
│
├── commodities/
│   ├── Cargo.toml
│   ├── COMMODITIES-DESIGN.md
│   ├── src/
│   ├── data/
│   ├── docs/
│   ├── tests/
│   └── benches/
│
├── jurisdiction/
│   ├── Cargo.toml
│   ├── JURISDICTION-DESIGN.md
│   ├── src/
│   ├── data/
│   ├── docs/
│   ├── tests/
│   └── benches/
│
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
│
└── tests/
```

Existing source files must remain until their migration or continued ownership has been explicitly established.

### 61\. Overall foundation architecture

Jurisdiction

Where and within which authority's scope does an activity occur?

Currency

Which monetary denomination is involved?

Money

What exact monetary amount is represented?

Units

What quantity or measurement is represented?

Commodities

What physical resource or standardised material is involved?

Financial Instruments

What contractual financial right or obligation exists?

Taxation and Compliance

Which obligations and regulatory rules apply?

Business domains

What economic activity occurred?

Accounting

How should the economic activity be financially recognised?

Ledger Core

How are financial recording invariants preserved?

Jurisdiction shall be one of Vimbai's foundational reference infrastructures, enabling the system to operate across different legal and geographical environments without embedding country-specific assumptions throughout the codebase.

### 62\. Repository verification and outstanding work

| Verification item                            | Status       |
| -------------------------------------------- | ------------ |
| Actual repository accessed                   | Verified     |
| Commit identified                            | Verified     |
| Common directory inspected                   | Verified     |
| Rust crate directory listings inspected      | Verified     |
| Jurisdiction directory existence checked     | Not present  |
| Existing Taxation source inspected           | Partial      |
| Existing Compliance source inspected         | Partial      |
| Existing Tenancy source inspected            | Partial      |
| Existing Accounting tax source inspected     | Partial      |
| Existing Security source inspected           | Partial      |
| Shared Currency source inspected             | Partial      |
| Shared Dates source inspected                | Partial      |
| Ledger Core public interface inspected       | Verified     |
| Repository governance inspected              | Partial      |
| Complete consumer source audit               | Outstanding  |
| Full reconciliation with preceding designs   | Outstanding  |
| Authoritative jurisdiction datasets acquired | Outstanding  |
| Dataset licensing verified                   | Outstanding  |
| Individual file design contracts completed   | Outstanding  |
| D4 certification                             | Not achieved |
| Repository modifications                     | None         |

The proposed package name, directory hierarchy, identity contracts, registry model and dependency boundaries are architectural decisions introduced in this design. They are not claims that these implementations already exist.

The ultimate objective is for `vimbai_jurisdiction` to provide universal jurisdictional reference infrastructure across every documented geographical, legal, regulatory, economic and historical environment, without duplicating Taxation, Compliance, Currency, Accounting, Security, Tenancy or Ledger Core.


## Candidate 120: source-bound reconciliation (NotRun)

Pinned evidence: [rust/crates/common/jurisdiction/JURISDICTION-DESIGN.md](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/common/jurisdiction/JURISDICTION-DESIGN.md#L2526). The pinned Common owner narrative preserves the quoted ownership boundary. Archived file-level coverage counts are planned scope, not a declaration that each target is reconciled or runtime-tested; held paths stay open.

Reconciliation rule: A literal territory code requires its reference register and edition, never an inferred legal outcome. See [J1](ACCEPTANCE-148.md#j1) (proposed NotRun).

File-specific proposed acceptance (NotRun): J1: code 012 appears under synthetic registers A and B; unqualified query returns ambiguity and a qualified query retains the leading zero and explicitly selected edition.

Archived requirements retained below as proposed design, not runtime or coverage evidence.

### Rev148: Jurisdiction file-level readiness

The mapped tree now has 508 colocated Rust companions. No source, manifest, dataset or workflow changed. [Acceptance cases](ACCEPTANCE-148.md) remain NotRun.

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
| FC-193 | `applicability/context.rs` | `context/jurisdiction_context.rs`, `resolution/resolver.rs`, `resolution/resolution_result.rs` |
| FC-195 | `authority/instruments.rs` | `authorities/authority_mandate.rs`, `treaties/`, `provenance/source_reference.rs` |
| FC-197 | `compatibility/mapping.rs` | `compatibility/migration_mapping.rs`, `compatibility/legacy_country_code.rs`, `definition/jurisdiction_alias.rs` |
| FC-199 | `identity/authority.rs` | `identity/authority_id.rs`, `authorities/authority_definition.rs` |
| FC-203 | `registry/validation.rs` | `validation/registry.rs`, `validation/validation_report.rs` |
| FC-205 | `territory/relationships.rs` | `relationships/relationship_graph.rs`, `relationships/containment.rs`, `relationships/overlap.rs` |
| FC-206 | `validity/bitemporal.rs` | `temporal/temporal_query.rs`, `temporal/effective_period.rs`, `temporal/knowledge_time.rs` |

### Decisions

| Question | Decision |
| --- | --- |
| Which law applies | This crate returns every match with its evidence. It never picks a winner between rival claims |
| No tax rule found | Taxation reports it. The default rate of 20 in today's tax code does not move here |
| Where instrument references go | The master has no `instruments` folder. Laws and treaties are references held in `authorities/`, `treaties/` and `provenance/` |

### One definition each

These pairs share a name and would define the same thing twice. The file on the left defines it. The one on the right uses it and adds only
what its own folder needs.

| Defines | Uses |
| --- | --- |
| `resolution/identity_resolution.rs` | `identity/identity_resolution.rs` |
| `relationships/delegation.rs` | `authorities/delegation.rs` |
| `supranational/customs_union.rs` | `functional/customs/customs_union.rs` |
| `historical/historical_country.rs` | `countries/historical_country.rs` |
| `definition/legal_basis.rs` | `legal_systems/legal_basis.rs` |
| `scope/geographical_scope.rs` | `geography/geographical_scope.rs` |
| `temporal/effective_period.rs` | `definition/effective_period.rs` |
| `interoperability/external_mapping.rs` | `standards/external_mapping.rs` |

### Still open

- The source of country and territory data is not chosen. Until then the crate holds Vimbai's own table of 244 places, the list Currency held, with
  the changes the owner's users meet. The official ISO 3166 lists are not copied.

### As built, 2026-12-28

The crate `vimbai_jurisdiction` exists with its first part: `identity`, `temporal`, `provenance`, `definition`, `relationships`, `registry`,
`resolution`, `context`, `countries`, `historical` and `standards/iso_3166/alpha2`. Every page in these folders says what was built and where it is
tested. The acceptance cases J0 to J4 of [ACCEPTANCE-148.md](ACCEPTANCE-148.md) are tests in `resolution/code_resolution.rs`,
`context/jurisdiction_context.rs`, `temporal/temporal_query.rs` and `registry/registry_builder.rs`.

- The first user is the places a Book is in: `/accounting/jurisdiction` and the page "Countries you are in". A Book names a place for a reason
  (where it is registered, where it works, where its records are kept and twelve more), with the days it holds. Two letters are read on the first day,
  so `RH` before 18 April 1980 is Southern Rhodesia and `ZW` from then on is Zimbabwe. Asking about a day returns every place named, what holds it, what
  came before it, and the Book's own taxes in force that day. A Book that said nothing is in no place, and nothing is guessed from its money.
- A register is put together and checked as a whole: a place that would hold itself on any day, a code given to two places at once, or two revisions
  that answer for the same days are refused, and the register in use stays as it was.
- Places are held as data. Each has an identity of its own, `vimbai/zw`, that does not follow a later name or code.
- The second part is `authorities` (what a body does, where, under which law, and which took over from which), `recognition` (positions on a
  place, kept side by side and never settled), `custom/registration.rs` (a business's own places, such as a sales region, beside the public ones
  and never changing them) and `resolution/name_resolution.rs` (places by their name on a day, used by `/accounting/jurisdictions?name=`). The
  places a Book is in list the authorities and claims of each.
- Every page of this crate now says what was built and where it is tested, where its subject lives, or why it was not built.
- Not built, because nothing in Vimbai needs them yet or their data has no chosen source: subdivisions, unions and their members, special and
  functional areas, legal systems, regimes, treaties, maritime, aviation, extraterritorial and customary places, boundaries, names in other
  languages, three-letter and numeric codes, lists in files, signed updates and diagnostics. No authority, union, claim or subdivision is in the
  register that comes with the program.
- A business's own places are built and wait for their user: no Book screen adds one yet.

The other tests this design names have not been written.
