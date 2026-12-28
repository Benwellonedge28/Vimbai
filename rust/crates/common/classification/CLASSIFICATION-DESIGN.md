**Status:** design specification. It is not evidence that anything described here is implemented. **Start with "How the two halves fit together", the last section.**

### VIMBAI — Universal Classification Infrastructure

### Comprehensive design document for `common/classification/`

The proposed `vimbai_classification` crate shall become Vimbai's authoritative common foundation for representing, managing, resolving, mapping, validating and preserving international, national, regional, industrial, commercial, statistical and organisation-specific classification systems.

Vimbai must be capable of classifying economic activities, industries, products, services, occupations, institutional sectors, expenditures, government functions, trade goods and other economic concepts across every jurisdiction.

Introducing a new classification standard, revising an industrial classification or establishing an organisation-specific classification must not require rewriting Accounting, Ledger Core, Inventory, Taxation, Financial Instruments or any other consuming component.

The architecture shall be data-driven, offline-first, sovereign, historically reproducible, internationally extensible, deterministic and independently verifiable.

### 1\. Repository verification

I accessed the actual Vimbai repository through the Repository Manager and inspected the current common directory.

| Property                 | Information                                                             |
| ------------------------ | ----------------------------------------------------------------------- |
| Repository               | Benwellonedge28/Vimbai                                                  |
| Inspected commit         | c3c716a4e15742c6515d6124e49444ebec4bf312                                |
| Proposed directory       | rust/crates/common/classification/                                      |
| Proposed package         | vimbai_classification                                                   |
| Proposed design document | CLASSIFICATION-DESIGN.md                                                |
| Architecture layer       | Common foundation                                                       |
| Implementation language  | Safe Rust                                                               |
| Target design readiness  | D4                                                                      |
| Deployment               | Offline, mobile, desktop, cloud, self-hosted, distributed and federated |

### 1.1 Verified existing directory structure

```text
rust/crates/common/
├── Cargo.toml
├── calendar/
│   └── CALENDAR-DESIGN.md
├── commodities/
│   └── COMMODITIES-DESIGN.md
├── currency/
│   └── CURRENCY-DESIGN.md
├── financial_instruments/
│   └── FINANCIAL-INSTRUMENTS.md
├── jurisdiction/
│   └── JURISDICTION-DESIGN.md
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

All six previously discussed specialist foundation design documents, including Calendar, are now present in the repository.

The `common/classification/` directory does not exist in the inspected commit. The six existing specialist directories currently contain design documents rather than implemented standalone Rust crates.

[View the inspected common directory](https://github.com/Benwellonedge28/Vimbai/tree/c3c716a4e15742c6515d6124e49444ebec4bf312/rust/crates/common).

### 1.2 Existing classification-related functionality

The repository already contains several forms of classification embedded within existing components.

| Existing source                                       | Verified functionality                                                            | Classification integration                                                   |
| ----------------------------------------------------- | --------------------------------------------------------------------------------- | ---------------------------------------------------------------------------- |
| common/src/lib.rs                                     | Shared favourable/adverse variance classification                                 | Retain financial interpretation within the appropriate calculation component |
| domains/accounting/src/chart.rs                       | Account types, account roles, normal balances and book-specific charts            | Preserve Accounting ownership                                                |
| domains/accounting/src/standards.rs                   | Accounting standards catalogue, account mappings, policies and compliance records | Consume shared classification references where appropriate                   |
| domains/accounting/assets/accounting-standards.json   | Existing accounting standards catalogue file                                      | Preserve accounting-specific definitions                                     |
| domains/analytics/src/benchmarking.rs                 | Industry benchmarking and metric categories                                       | Consume standard industry classifications                                    |
| kernel/ledger-core/src/lib.rs                         | Double-entry, hash-chain, reversal and analytics interfaces                       | Preserve Ledger Core responsibilities                                        |
| common/commodities/COMMODITIES-DESIGN.md              | Proposed commodity identity and classification infrastructure                     | Share general classification infrastructure                                  |
| common/financial_instruments/FINANCIAL-INSTRUMENTS.md | Proposed financial instrument identity and classification infrastructure          | Preserve instrument-specific semantics                                       |
| common/jurisdiction/JURISDICTION-DESIGN.md            | Proposed jurisdiction identity and classification infrastructure                  | Consume jurisdiction references without duplicating them                     |

### 1.3 Existing limitations and architectural opportunities

The inspected portions of the actual source establish several opportunities for improvement.

| Finding                                                                            | Proposed resolution                                                                                  |
| ---------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------- |
| Accounting defines account types using string values                               | Accounting retains semantic ownership; Classification may provide reusable vocabulary infrastructure |
| Accounting contains predefined opening charts                                      | Preserve book-specific charts and allow independently versioned classification references            |
| Analytics defines four fixed metric categories                                     | Permit extensible metric vocabularies where compatible with analytics contracts                      |
| Accounting standards contain account mappings                                      | Reuse generic mapping primitives without moving accounting policy decisions                          |
| Common has no dedicated classification registry                                    | Introduce a shared, versioned registry                                                               |
| Commodity and financial instrument designs include classification responsibilities | Reconcile generic taxonomy functionality to prevent duplicate engines                                |

For example, the existing Analytics implementation declares:

```rust
pub const CATEGORIES: [&str; 4] = [
    "financial",
    "operational",
    "customer",
    "growth",
];
```

These categories are legitimate analytics concepts. However, an extensible classification registry would allow additional categories without necessarily modifying the underlying taxonomy infrastructure.

The existing Accounting chart defines account types, normal balances and account roles. These must not be replaced with arbitrary generic classifications because they carry accounting semantics and enforce financial behaviour.

### 1.4 Repository evidence

* [Common public interface](https://github.com/Benwellonedge28/Vimbai/blob/c3c716a4e15742c6515d6124e49444ebec4bf312/rust/crates/common/src/lib.rs)

* [Common Cargo.toml](https://github.com/Benwellonedge28/Vimbai/blob/c3c716a4e15742c6515d6124e49444ebec4bf312/rust/crates/common/Cargo.toml)

* [Accounting chart](https://github.com/Benwellonedge28/Vimbai/blob/c3c716a4e15742c6515d6124e49444ebec4bf312/rust/crates/domains/accounting/src/chart.rs)

* [Accounting standards](https://github.com/Benwellonedge28/Vimbai/blob/c3c716a4e15742c6515d6124e49444ebec4bf312/rust/crates/domains/accounting/src/standards.rs)

* [Analytics benchmarking](https://github.com/Benwellonedge28/Vimbai/blob/c3c716a4e15742c6515d6124e49444ebec4bf312/rust/crates/domains/analytics/src/benchmarking.rs)

* [Ledger Core public interface](https://github.com/Benwellonedge28/Vimbai/blob/c3c716a4e15742c6515d6124e49444ebec4bf312/rust/crates/kernel/ledger-core/src/lib.rs)

### 2\. Institutional purpose

The Classification crate shall provide a universal foundation for organising economic information according to internationally recognised, nationally established, industry-specific and independently defined classification systems.

It shall answer questions such as:

* Which industry does an organisation operate in?

* Which economic activities does it undertake?

* How should a product or service be categorised?

* Which international trade classification applies to a commodity?

* Which institutional sector does an organisation belong to?

* Which government function does expenditure support?

* Which occupational classification describes a particular job?

* How does a national classification correspond to an international classification?

* Which classification revision applied when a historical transaction occurred?

* How can information from different classification systems be compared?

Classification must become reusable infrastructure rather than a collection of unrelated category lists distributed throughout Vimbai.

### 3\. Fundamental design objectives

| Objective            | Mandatory requirement                                             |
| -------------------- | ----------------------------------------------------------------- |
| Universality         | Support documented classification systems worldwide               |
| Extensibility        | Add schemes without rewriting consumers                           |
| Independence         | No dependency on business-domain implementations                  |
| Determinism          | Identical inputs and registry revisions produce identical results |
| Historical integrity | Preserve previous classification revisions                        |
| Interoperability     | Support international and national classification systems         |
| Sovereignty          | Independently maintained classification registries                |
| Offline-first        | Local classification lookup and mapping                           |
| Scalability          | No arbitrary limits on classifications or hierarchy depth         |
| Security             | Authenticated reference-data updates                              |
| Precision            | Preserve exact identifiers and classification codes               |
| Localisation         | Multilingual names, descriptions and synonyms                     |
| Explainability       | Every mapping and classification decision traceable               |
| Inclusiveness        | Support formal, informal and emerging economic activities         |
| Resilience           | Failed updates must not corrupt existing registries               |
| Privacy              | No unnecessary disclosure of classified business information      |
| Safety               | Safe Rust throughout crate-owned implementation                   |
| Longevity            | Support future classification reforms                             |
| Modularity           | Avoid duplication across Vimbai crates                            |

### 4\. Architectural responsibility boundaries

### 4.1 Responsibility ownership

| Responsibility                               | Owning component               |
| -------------------------------------------- | ------------------------------ |
| Classification scheme identities             | Classification                 |
| Classification code registries               | Classification                 |
| Generic taxonomy definitions                 | Classification                 |
| Hierarchical category relationships          | Classification                 |
| Classification crosswalks                    | Classification                 |
| Classification revision management           | Classification                 |
| Generic classification validation            | Classification                 |
| Classification search and discovery          | Classification                 |
| Classification assignment contracts          | Classification                 |
| Economic activity classifications            | Classification                 |
| Industrial classifications                   | Classification                 |
| Product and service classifications          | Classification                 |
| Occupational classifications                 | Classification                 |
| Institutional sector classifications         | Classification                 |
| Statistical classifications                  | Classification                 |
| Commodity identities and specifications      | Commodities                    |
| Currency identities                          | Currency                       |
| Financial instrument contractual definitions | Financial Instruments          |
| Measurement units                            | Units                          |
| Country and territory identities             | Jurisdiction                   |
| Temporal computation                         | Calendar                       |
| General standards catalogue                  | Proposed Standards foundation  |
| Chart of accounts                            | Accounting                     |
| Accounting recognition and measurement       | Accounting                     |
| Accounting policy classification             | Accounting                     |
| Tax treatment and eligibility                | Taxation                       |
| Financial risk assessment                    | Risk                           |
| Product and stock records                    | Inventory and relevant domains |
| Financial transaction records                | Ledger and storage             |
| Security clearance decisions                 | Security                       |
| User roles and permissions                   | RBAC and ABAC                  |
| Statistical calculations                     | Statistics                     |
| Intelligent recommendations                  | Intelligence                   |
| Database persistence                         | Storage infrastructure         |

Classification shall provide the language and structure used to categorise information.

It must not independently determine the financial, regulatory, security or legal consequences of a category.

### 4.2 Conceptual architecture

Classification provides reusable semantic infrastructure without absorbing business-domain responsibilities.

### 4.3 Dependency rules

The Classification crate must not depend on Accounting, Ledger Core, Inventory, Taxation, Analytics, Security or other consuming business domains.

Dependencies on other common foundations must be reconciled through an acyclic dependency graph.

Where Commodity, Currency or Financial Instruments require classification functionality, they shall consume Classification contracts rather than implement competing generic taxonomy engines.

Classification must not simultaneously depend on those consumers.

### 5\. Universal classification coverage

Vimbai shall support classification systems across the entire economic environment.

| Classification family    | Examples                                         |
| ------------------------ | ------------------------------------------------ |
| Economic activities      | Agriculture, manufacturing, services             |
| Industries               | Mining, banking, telecommunications              |
| Products                 | Manufactured and agricultural goods              |
| Services                 | Professional, commercial and public services     |
| Commodities              | Raw materials and internationally traded goods   |
| International trade      | Imports, exports and tariff nomenclature         |
| Occupations              | Jobs and professional activities                 |
| Skills                   | Occupational competencies                        |
| Education                | Educational programmes and qualifications        |
| Institutional sectors    | Households, corporations, government             |
| Government functions     | Health, defence, education, infrastructure       |
| Household consumption    | Food, housing, transport                         |
| Nonprofit activities     | Charitable and community services                |
| Environmental activities | Conservation and environmental protection        |
| Energy                   | Energy products and activities                   |
| Transport                | Transport services and modes                     |
| Agriculture              | Crops, livestock and agricultural activities     |
| Construction             | Buildings and construction activities            |
| Research                 | Scientific and technological fields              |
| Digital economy          | Digital services and economic activities         |
| Financial activities     | Financial services and statistical groupings     |
| Public finance           | Economic and functional expenditure categories   |
| Economic events          | Shared descriptive event vocabularies            |
| Custom classifications   | Organisation-defined and book-defined categories |

New classification families must be introduced through registered definitions wherever possible.

### 6\. International classification standards

### 6.1 Economic activities and industries

| Standard                     | Purpose                                                |
| ---------------------------- | ------------------------------------------------------ |
| ISIC                         | International Standard Industrial Classification       |
| NACE                         | European economic activity classification              |
| NAICS                        | North American industry classification                 |
| ANZSIC                       | Australian and New Zealand industry classification     |
| UK SIC                       | United Kingdom industrial classification               |
| JSIC                         | Japanese industrial classification                     |
| NIC                          | Indian industrial classification                       |
| National adaptations of ISIC | Jurisdiction-specific economic activity classification |

The registry must accommodate every reliably documented national classification rather than privileging one country's system.

### 6.2 Products, commodities and trade

| Standard                      | Purpose                                     |
| ----------------------------- | ------------------------------------------- |
| CPC                           | Central Product Classification              |
| HS                            | Harmonized System                           |
| SITC                          | Standard International Trade Classification |
| BEC                           | Broad Economic Categories                   |
| CPA                           | Classification of Products by Activity      |
| UNSPSC                        | Products and services classification        |
| GS1 GPC                       | Global Product Classification               |
| CPV                           | Common Procurement Vocabulary               |
| PRODCOM                       | Industrial production classifications       |
| National tariff nomenclatures | Jurisdiction-specific trade classifications |

Product identifiers such as GTINs must not be confused with product classification codes.

### 6.3 Occupations and education

| Standard                              | Purpose                                                      |
| ------------------------------------- | ------------------------------------------------------------ |
| ISCO                                  | International Standard Classification of Occupations         |
| SOC                                   | Standard Occupational Classification                         |
| ESCO                                  | European skills, competences, qualifications and occupations |
| ISCED                                 | International Standard Classification of Education           |
| ISCED-F                               | Fields of education and training                             |
| National occupational classifications | Local employment classifications                             |
| National qualifications frameworks    | Educational and professional levels                          |

### 6.4 Government and institutional classifications

| Standard                        | Purpose                                                                      |
| ------------------------------- | ---------------------------------------------------------------------------- |
| COFOG                           | Classification of the Functions of Government                                |
| COICOP                          | Classification of Individual Consumption According to Purpose                |
| COPNI                           | Classification of the Purposes of Non-Profit Institutions Serving Households |
| COPP                            | Classification of Outlays of Producers by Purpose                            |
| SNA sector classifications      | Institutional sectors                                                        |
| GFS classifications             | Government finance statistical categories                                    |
| National budget classifications | Government-specific budget structures                                        |

The full SNA and GFS accounting or statistical methodologies do not belong inside Classification.

Only their relevant classification structures, references and mappings shall be represented here.

### 6.5 Environmental and resource classifications

| Standard                     | Purpose                                              |
| ---------------------------- | ---------------------------------------------------- |
| SEEA-related classifications | Environmental-economic categories                    |
| CEPA                         | Environmental protection activities                  |
| CReMA                        | Resource management activities                       |
| SIEC                         | Standard International Energy Product Classification |
| FAO classifications          | Agricultural, fisheries and forestry categories      |
| Land-use classifications     | Land-use and land-cover categories                   |
| Waste classifications        | Waste and recycling categories                       |

### 6.6 Financial classifications

The registry shall accommodate applicable classification vocabularies associated with:

* ISO 10962 CFI.

* Institutional financial sectors.

* Financial instrument statistical categories.

* Financial services activities.

* Government debt categories.

* Investment sector groupings.

* Commercial industry classifications such as GICS and ICB, subject to licensing.

Financial Instruments shall retain responsibility for instrument-specific code semantics, contractual terms and instrument validation.

Classification shall provide reusable vocabulary, hierarchy and mapping infrastructure.

### 7\. Comprehensive proposed directory structure

All directories and files below are proposed implementation targets, not claims about existing repository contents.

```text
rust/crates/common/classification/
│
├── Cargo.toml
├── README.md
├── CLASSIFICATION-DESIGN.md
├── CHANGELOG.md
│
├── src/
│   ├── lib.rs
│   ├── error.rs
│   │
│   ├── identity/
│   │   ├── mod.rs
│   │   ├── scheme_id.rs
│   │   ├── scheme_revision_id.rs
│   │   ├── concept_id.rs
│   │   ├── concept_revision_id.rs
│   │   ├── classification_code.rs
│   │   ├── namespace.rs
│   │   ├── authority_reference.rs
│   │   ├── mapping_id.rs
│   │   ├── assignment_id.rs
│   │   └── snapshot_id.rs
│   │
│   ├── schemes/
│   │   ├── mod.rs
│   │   ├── scheme.rs
│   │   ├── definition.rs
│   │   ├── revision.rs
│   │   ├── scheme_family.rs
│   │   ├── scheme_scope.rs
│   │   ├── scheme_status.rs
│   │   ├── capabilities.rs
│   │   ├── code_structure.rs
│   │   ├── coverage.rs
│   │   ├── jurisdiction_scope.rs
│   │   └── authority.rs
│   │
│   ├── concepts/
│   │   ├── mod.rs
│   │   ├── concept.rs
│   │   ├── definition.rs
│   │   ├── preferred_label.rs
│   │   ├── alternative_label.rs
│   │   ├── hidden_label.rs
│   │   ├── notation.rs
│   │   ├── description.rs
│   │   ├── scope_note.rs
│   │   ├── inclusion_note.rs
│   │   ├── exclusion_note.rs
│   │   ├── example.rs
│   │   ├── concept_status.rs
│   │   ├── residual_category.rs
│   │   └── concept_revision.rs
│   │
│   ├── codes/
│   │   ├── mod.rs
│   │   ├── code.rs
│   │   ├── code_pattern.rs
│   │   ├── code_segment.rs
│   │   ├── normalization.rs
│   │   ├── formatting.rs
│   │   ├── validation.rs
│   │   ├── aliases.rs
│   │   ├── reserved.rs
│   │   └── historical.rs
│   │
│   ├── taxonomy/
│   │   ├── mod.rs
│   │   ├── taxonomy.rs
│   │   ├── node.rs
│   │   ├── root.rs
│   │   ├── level.rs
│   │   ├── path.rs
│   │   ├── depth.rs
│   │   ├── tree.rs
│   │   ├── directed_acyclic_graph.rs
│   │   ├── polyhierarchy.rs
│   │   ├── collections.rs
│   │   ├── ordered_collections.rs
│   │   ├── partition.rs
│   │   ├── exclusivity.rs
│   │   └── exhaustiveness.rs
│   │
│   ├── relationships/
│   │   ├── mod.rs
│   │   ├── relationship.rs
│   │   ├── relationship_type.rs
│   │   ├── broader.rs
│   │   ├── narrower.rs
│   │   ├── related.rs
│   │   ├── equivalent.rs
│   │   ├── predecessor.rs
│   │   ├── successor.rs
│   │   ├── dependency.rs
│   │   ├── inverse.rs
│   │   ├── transitivity.rs
│   │   └── constraints.rs
│   │
│   ├── traversal/
│   │   ├── mod.rs
│   │   ├── ancestors.rs
│   │   ├── descendants.rs
│   │   ├── children.rs
│   │   ├── parents.rs
│   │   ├── siblings.rs
│   │   ├── paths.rs
│   │   ├── common_ancestor.rs
│   │   ├── reachability.rs
│   │   ├── cycle_detection.rs
│   │   └── iterator.rs
│   │
│   ├── dimensions/
│   │   ├── mod.rs
│   │   ├── dimension.rs
│   │   ├── facet.rs
│   │   ├── dimension_definition.rs
│   │   ├── dimension_value.rs
│   │   ├── cardinality.rs
│   │   ├── compatibility.rs
│   │   ├── composite_classification.rs
│   │   └── validation.rs
│   │
│   ├── classification/
│   │   ├── mod.rs
│   │   ├── classification_reference.rs
│   │   ├── classification_set.rs
│   │   ├── classification_context.rs
│   │   ├── classification_request.rs
│   │   ├── classification_result.rs
│   │   ├── classification_status.rs
│   │   ├── primary.rs
│   │   ├── secondary.rs
│   │   ├── multiple.rs
│   │   ├── unclassified.rs
│   │   └── unknown.rs
│   │
│   ├── assignments/
│   │   ├── mod.rs
│   │   ├── assignment.rs
│   │   ├── subject_reference.rs
│   │   ├── assignment_context.rs
│   │   ├── assignment_source.rs
│   │   ├── assignment_method.rs
│   │   ├── assignment_status.rs
│   │   ├── evidence_reference.rs
│   │   ├── confidence.rs
│   │   ├── effective_period.rs
│   │   ├── assignment_revision.rs
│   │   ├── supersession.rs
│   │   └── validation.rs
│   │
│   ├── mappings/
│   │   ├── mod.rs
│   │   ├── mapping.rs
│   │   ├── mapping_set.rs
│   │   ├── mapping_revision.rs
│   │   ├── mapping_context.rs
│   │   ├── mapping_result.rs
│   │   ├── mapping_status.rs
│   │   ├── mapping_direction.rs
│   │   ├── mapping_cardinality.rs
│   │   ├── mapping_evidence.rs
│   │   │
│   │   ├── relations/
│   │   │   ├── mod.rs
│   │   │   ├── exact.rs
│   │   │   ├── close.rs
│   │   │   ├── broader.rs
│   │   │   ├── narrower.rs
│   │   │   ├── related.rs
│   │   │   ├── partial.rs
│   │   │   └── unmapped.rs
│   │   │
│   │   ├── cardinalities/
│   │   │   ├── mod.rs
│   │   │   ├── one_to_one.rs
│   │   │   ├── one_to_many.rs
│   │   │   ├── many_to_one.rs
│   │   │   └── many_to_many.rs
│   │   │
│   │   ├── allocation/
│   │   │   ├── mod.rs
│   │   │   ├── weight.rs
│   │   │   ├── weight_set.rs
│   │   │   ├── allocation_basis.rs
│   │   │   ├── coverage.rs
│   │   │   └── validation.rs
│   │   │
│   │   └── resolution/
│   │       ├── mod.rs
│   │       ├── resolver.rs
│   │       ├── direct.rs
│   │       ├── chained.rs
│   │       ├── conditional.rs
│   │       ├── ambiguity.rs
│   │       ├── conflict.rs
│   │       └── information_loss.rs
│   │
│   ├── crosswalks/
│   │   ├── mod.rs
│   │   ├── crosswalk.rs
│   │   ├── crosswalk_definition.rs
│   │   ├── correspondence_table.rs
│   │   ├── source_revision.rs
│   │   ├── target_revision.rs
│   │   ├── crosswalk_query.rs
│   │   ├── coverage.rs
│   │   └── verification.rs
│   │
│   ├── aggregation/
│   │   ├── mod.rs
│   │   ├── rollup_plan.rs
│   │   ├── drilldown_plan.rs
│   │   ├── membership.rs
│   │   ├── partition.rs
│   │   ├── duplicate_membership.rs
│   │   ├── allocation_plan.rs
│   │   └── validation.rs
│   │
│   ├── rules/
│   │   ├── mod.rs
│   │   ├── rule.rs
│   │   ├── rule_set.rs
│   │   ├── predicate.rs
│   │   ├── expression.rs
│   │   ├── evaluator.rs
│   │   ├── precedence.rs
│   │   ├── specificity.rs
│   │   ├── conflict.rs
│   │   ├── explanation.rs
│   │   └── validation.rs
│   │
│   ├── search/
│   │   ├── mod.rs
│   │   ├── query.rs
│   │   ├── exact_code.rs
│   │   ├── exact_label.rs
│   │   ├── prefix.rs
│   │   ├── synonyms.rs
│   │   ├── full_text.rs
│   │   ├── fuzzy_match.rs
│   │   ├── filters.rs
│   │   ├── ranking.rs
│   │   ├── pagination.rs
│   │   └── search_result.rs
│   │
│   ├── discovery/
│   │   ├── mod.rs
│   │   ├── scheme_discovery.rs
│   │   ├── concept_discovery.rs
│   │   ├── jurisdiction_discovery.rs
│   │   ├── available_revisions.rs
│   │   ├── applicable_schemes.rs
│   │   └── coverage_discovery.rs
│   │
│   ├── standards/
│   │   ├── mod.rs
│   │   ├── standard_reference.rs
│   │   ├── standard_profile.rs
│   │   │
│   │   ├── economic_activity/
│   │   │   ├── mod.rs
│   │   │   ├── isic.rs
│   │   │   ├── nace.rs
│   │   │   ├── naics.rs
│   │   │   ├── anzsic.rs
│   │   │   └── national_adaptations.rs
│   │   │
│   │   ├── products_services/
│   │   │   ├── mod.rs
│   │   │   ├── cpc.rs
│   │   │   ├── cpa.rs
│   │   │   ├── unspsc.rs
│   │   │   ├── gs1_gpc.rs
│   │   │   ├── cpv.rs
│   │   │   └── prodcom.rs
│   │   │
│   │   ├── trade/
│   │   │   ├── mod.rs
│   │   │   ├── hs.rs
│   │   │   ├── sitc.rs
│   │   │   ├── bec.rs
│   │   │   └── national_tariff.rs
│   │   │
│   │   ├── occupations/
│   │   │   ├── mod.rs
│   │   │   ├── isco.rs
│   │   │   ├── soc.rs
│   │   │   ├── esco.rs
│   │   │   └── national.rs
│   │   │
│   │   ├── education/
│   │   │   ├── mod.rs
│   │   │   ├── isced.rs
│   │   │   ├── isced_fields.rs
│   │   │   └── national.rs
│   │   │
│   │   ├── institutional/
│   │   │   ├── mod.rs
│   │   │   ├── sna_sectors.rs
│   │   │   ├── gfs_categories.rs
│   │   │   └── national_sectors.rs
│   │   │
│   │   ├── expenditure/
│   │   │   ├── mod.rs
│   │   │   ├── cofog.rs
│   │   │   ├── coicop.rs
│   │   │   ├── copni.rs
│   │   │   └── copp.rs
│   │   │
│   │   ├── environmental/
│   │   │   ├── mod.rs
│   │   │   ├── seea.rs
│   │   │   ├── cepa.rs
│   │   │   ├── crema.rs
│   │   │   └── land_use.rs
│   │   │
│   │   ├── resources/
│   │   │   ├── mod.rs
│   │   │   ├── siec.rs
│   │   │   ├── agriculture.rs
│   │   │   ├── fisheries.rs
│   │   │   └── forestry.rs
│   │   │
│   │   └── financial/
│   │       ├── mod.rs
│   │       ├── instrument_references.rs
│   │       ├── financial_sectors.rs
│   │       ├── industry_groupings.rs
│   │       └── statistical_categories.rs
│   │
│   ├── national/
│   │   ├── mod.rs
│   │   ├── national_scheme.rs
│   │   ├── adaptation.rs
│   │   ├── jurisdiction_reference.rs
│   │   ├── national_extension.rs
│   │   ├── national_crosswalk.rs
│   │   └── validation.rs
│   │
│   ├── custom/
│   │   ├── mod.rs
│   │   ├── custom_scheme.rs
│   │   ├── custom_concept.rs
│   │   ├── custom_dimension.rs
│   │   ├── custom_hierarchy.rs
│   │   ├── custom_mapping.rs
│   │   ├── custom_rule.rs
│   │   ├── template.rs
│   │   ├── extension.rs
│   │   └── validation.rs
│   │
│   ├── lifecycle/
│   │   ├── mod.rs
│   │   ├── introduction.rs
│   │   ├── publication.rs
│   │   ├── activation.rs
│   │   ├── revision.rs
│   │   ├── deprecation.rs
│   │   ├── withdrawal.rs
│   │   ├── replacement.rs
│   │   ├── split.rs
│   │   ├── merge.rs
│   │   └── reclassification.rs
│   │
│   ├── historical/
│   │   ├── mod.rs
│   │   ├── historical_scheme.rs
│   │   ├── historical_concept.rs
│   │   ├── historical_code.rs
│   │   ├── historical_mapping.rs
│   │   ├── effective_period.rs
│   │   ├── knowledge_time.rs
│   │   ├── revision_history.rs
│   │   └── historical_resolution.rs
│   │
│   ├── localisation/
│   │   ├── mod.rs
│   │   ├── language_reference.rs
│   │   ├── translated_label.rs
│   │   ├── translated_definition.rs
│   │   ├── synonym.rs
│   │   ├── transliteration.rs
│   │   ├── regional_terminology.rs
│   │   ├── fallback.rs
│   │   └── translation_provenance.rs
│   │
│   ├── registry/
│   │   ├── mod.rs
│   │   ├── registry.rs
│   │   ├── registry_reader.rs
│   │   ├── registry_builder.rs
│   │   ├── registration.rs
│   │   ├── lookup.rs
│   │   ├── query.rs
│   │   │
│   │   ├── indexes/
│   │   │   ├── mod.rs
│   │   │   ├── scheme_index.rs
│   │   │   ├── code_index.rs
│   │   │   ├── concept_index.rs
│   │   │   ├── hierarchy_index.rs
│   │   │   ├── mapping_index.rs
│   │   │   ├── language_index.rs
│   │   │   ├── jurisdiction_index.rs
│   │   │   └── temporal_index.rs
│   │   │
│   │   ├── snapshots/
│   │   │   ├── mod.rs
│   │   │   ├── snapshot.rs
│   │   │   ├── manifest.rs
│   │   │   ├── comparison.rs
│   │   │   └── retention.rs
│   │   │
│   │   └── overlays/
│   │       ├── mod.rs
│   │       ├── organisation.rs
│   │       ├── book.rs
│   │       ├── local.rs
│   │       ├── federated.rs
│   │       └── resolution.rs
│   │
│   ├── validation/
│   │   ├── mod.rs
│   │   ├── scheme.rs
│   │   ├── concept.rs
│   │   ├── code.rs
│   │   ├── hierarchy.rs
│   │   ├── relationships.rs
│   │   ├── mapping.rs
│   │   ├── crosswalk.rs
│   │   ├── assignment.rs
│   │   ├── temporal.rs
│   │   ├── namespace.rs
│   │   ├── completeness.rs
│   │   ├── registry.rs
│   │   └── validation_report.rs
│   │
│   ├── provenance/
│   │   ├── mod.rs
│   │   ├── source_reference.rs
│   │   ├── source_authority.rs
│   │   ├── publication.rs
│   │   ├── verification_status.rs
│   │   ├── evidence.rs
│   │   ├── licensing.rs
│   │   └── source_history.rs
│   │
│   ├── integrity/
│   │   ├── mod.rs
│   │   ├── canonical_representation.rs
│   │   ├── digest_reference.rs
│   │   ├── signature_envelope.rs
│   │   ├── manifest_validation.rs
│   │   └── verifier.rs
│   │
│   ├── interoperability/
│   │   ├── mod.rs
│   │   ├── canonical_schema.rs
│   │   ├── schema_version.rs
│   │   ├── json.rs
│   │   ├── csv.rs
│   │   ├── xml.rs
│   │   ├── skos.rs
│   │   ├── rdf.rs
│   │   ├── json_ld.rs
│   │   ├── sdmx.rs
│   │   ├── import.rs
│   │   └── export.rs
│   │
│   ├── compatibility/
│   │   ├── mod.rs
│   │   ├── legacy_category.rs
│   │   ├── legacy_code.rs
│   │   ├── legacy_mapping.rs
│   │   ├── migration_plan.rs
│   │   └── migration_report.rs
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
│   │   └── recovery.rs
│   │
│   └── diagnostics/
│       ├── mod.rs
│       ├── registry_health.rs
│       ├── scheme_coverage.rs
│       ├── mapping_coverage.rs
│       ├── orphan_concepts.rs
│       ├── duplicate_codes.rs
│       ├── unresolved_mappings.rs
│       ├── hierarchy_conflicts.rs
│       ├── stale_definitions.rs
│       └── diagnostic.rs
│
├── data/
│   ├── README.md
│   │
│   ├── economic_activity/
│   │   ├── isic/
│   │   │   ├── revisions/
│   │   │   ├── concepts/
│   │   │   └── correspondence/
│   │   ├── nace/
│   │   ├── naics/
│   │   ├── anzsic/
│   │   └── national/
│   │
│   ├── products_services/
│   │   ├── cpc/
│   │   ├── cpa/
│   │   ├── unspsc/
│   │   ├── gs1_gpc/
│   │   ├── cpv/
│   │   └── prodcom/
│   │
│   ├── trade/
│   │   ├── hs/
│   │   ├── sitc/
│   │   ├── bec/
│   │   └── national_tariffs/
│   │
│   ├── occupations/
│   │   ├── isco/
│   │   ├── soc/
│   │   ├── esco/
│   │   └── national/
│   │
│   ├── education/
│   │   ├── isced/
│   │   ├── isced_fields/
│   │   └── national/
│   │
│   ├── institutional/
│   │   ├── sna/
│   │   ├── gfs/
│   │   └── national/
│   │
│   ├── expenditure/
│   │   ├── cofog/
│   │   ├── coicop/
│   │   ├── copni/
│   │   └── copp/
│   │
│   ├── environmental/
│   │   ├── seea/
│   │   ├── cepa/
│   │   ├── crema/
│   │   ├── land_use/
│   │   └── waste/
│   │
│   ├── resources/
│   │   ├── energy/
│   │   ├── agriculture/
│   │   ├── fisheries/
│   │   └── forestry/
│   │
│   ├── financial/
│   │   ├── statistical_categories/
│   │   ├── institutional_sectors/
│   │   └── licensed_industry_groupings/
│   │
│   ├── geographical_indexes/
│   │   ├── africa/
│   │   ├── asia/
│   │   ├── europe/
│   │   ├── north_america/
│   │   ├── south_america/
│   │   ├── oceania/
│   │   └── international/
│   │
│   ├── crosswalks/
│   │   ├── international/
│   │   ├── national/
│   │   ├── inter_revision/
│   │   └── cross_domain/
│   │
│   ├── custom_templates/
│   ├── historical/
│   ├── localisation/
│   ├── schemas/
│   ├── snapshots/
│   ├── manifests/
│   └── licenses/
│
├── docs/
│   ├── architecture/
│   ├── contracts/
│   ├── decisions/
│   ├── classification_model/
│   ├── taxonomy_model/
│   ├── relationship_model/
│   ├── mapping_model/
│   ├── assignment_model/
│   ├── international_standards/
│   ├── national_classifications/
│   ├── custom_classifications/
│   ├── data_governance/
│   ├── interoperability/
│   ├── security/
│   ├── migration/
│   ├── verification/
│   └── file_specifications/
│
├── tests/
│   ├── identity/
│   ├── schemes/
│   ├── concepts/
│   ├── codes/
│   ├── taxonomy/
│   ├── relationships/
│   ├── traversal/
│   ├── dimensions/
│   ├── assignments/
│   ├── mappings/
│   ├── crosswalks/
│   ├── aggregation/
│   ├── rules/
│   ├── search/
│   ├── standards/
│   ├── national/
│   ├── custom/
│   ├── historical/
│   ├── localisation/
│   ├── registry/
│   ├── validation/
│   ├── provenance/
│   ├── integrity/
│   ├── interoperability/
│   ├── compatibility/
│   ├── updates/
│   ├── recovery/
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
    ├── code_lookup.rs
    ├── concept_search.rs
    ├── hierarchy_traversal.rs
    ├── mapping_resolution.rs
    ├── crosswalk_lookup.rs
    ├── aggregation_planning.rs
    ├── registry_loading.rs
    └── concurrent_readers.rs
```

### 7.1 Structural requirements

The directory structure must not encourage unnecessary duplication.

Standard-specific Rust files shall exist only where a standard requires specialised parsing, validation or interoperability behaviour.

A national classification that follows an existing generic schema should be introduced entirely through reference data.

Vimbai must not require a Rust source file for every country, industry, product or occupation.

### 8\. Classification identity architecture

Every classification scheme shall possess a stable identity independent of its display name.

| Identifier               | Responsibility                         |
| ------------------------ | -------------------------------------- |
| SchemeId                 | Permanent scheme identity              |
| SchemeRevisionId         | Immutable scheme revision              |
| ConceptId                | Stable semantic concept identity       |
| ConceptRevisionId        | Immutable concept definition           |
| ClassificationCode       | Code assigned within a scheme revision |
| MappingId                | Mapping identity                       |
| CrosswalkId              | Correspondence table identity          |
| AssignmentId             | Classification assignment identity     |
| ClassificationSnapshotId | Immutable registry snapshot            |
| NamespaceId              | Authority or ownership namespace       |

Classification codes must not be treated as globally unique.

The same code can represent different concepts in different schemes or revisions.

A complete reference must therefore identify the scheme, revision and concept.

### 9\. Canonical classification contracts

Illustrative proposed Rust contracts:

```rust
#![forbid(unsafe_code)]

pub struct ClassificationReference {
    scheme: SchemeId,
    revision: SchemeRevisionId,
    concept: ConceptId,
}

pub struct ClassificationConcept {
    identity: ConceptId,
    revision: ConceptRevisionId,
    code: ClassificationCode,
    definition: ConceptDefinition,
    labels: LocalisedLabels,
    status: ConceptStatus,
    provenance: SourceReference,
}

pub struct ClassificationScheme {
    identity: SchemeId,
    revision: SchemeRevisionId,
    namespace: NamespaceId,
    definition: SchemeDefinition,
    capabilities: SchemeCapabilities,
}
```

These are conceptual contracts, not existing repository types.

Constructors shall validate identity, code structure, scheme membership and applicable invariants.

Canonical types must not depend on JSON objects as their authoritative internal representation.

### 10\. Classification code representation

Classification codes shall support:

| Code property                | Requirement                             |
| ---------------------------- | --------------------------------------- |
| Numeric codes                | Supported                               |
| Alphabetic codes             | Supported                               |
| Alphanumeric codes           | Supported                               |
| Leading zeros                | Preserved                               |
| Segmented codes              | Supported                               |
| Hierarchical codes           | Supported                               |
| Non-hierarchical codes       | Supported                               |
| Authority-defined separators | Preserved                               |
| Historical codes             | Supported                               |
| Custom codes                 | Supported                               |
| Unicode codes                | Supported where permitted by the scheme |

A classification code must not automatically be converted into an integer.

For example:

```text
0010
0100
A
A.01
01.11
0101.21
ORG:AGRICULTURE:001
```

Leading zeros and separators may carry meaning.

Code normalisation must follow the relevant scheme's explicit rules.

### 11\. Taxonomy infrastructure

The crate shall support multiple classification structures.

| Structure              | Required support                         |
| ---------------------- | ---------------------------------------- |
| Flat vocabulary        | Independent categories                   |
| Tree                   | Single-parent hierarchy                  |
| Directed acyclic graph | Multiple valid parent relationships      |
| Polyhierarchy          | Concepts appearing in several branches   |
| Faceted classification | Independent descriptive dimensions       |
| Ordered collection     | Explicitly ordered concepts              |
| Partition              | Mutually exclusive groups                |
| Overlapping collection | Non-exclusive membership                 |
| Custom hierarchy       | Validated organisation-defined structure |

Hierarchy depth shall be data-driven.

The crate must not assume every classification consists of sections, divisions, groups and classes.

### 12\. Semantic relationships

Classification shall distinguish different relationships rather than treating every connection as a parent-child relationship.

| Relationship          | Meaning                                     |
| --------------------- | ------------------------------------------- |
| Broader               | More general concept                        |
| Narrower              | More specific concept                       |
| Related               | Associated concept                          |
| Equivalent            | Explicitly established semantic equivalence |
| Predecessor           | Earlier concept                             |
| Successor             | Replacement or later concept                |
| Member                | Membership within a collection              |
| Partially overlapping | Shared but non-identical scope              |
| Disjoint              | Mutually exclusive scope where defined      |

Hierarchical relationships must be checked for prohibited cycles.

Non-hierarchical associations may legitimately form cycles and must not be rejected merely because they are cyclic.

### 13\. Multidimensional classification

An economic object may require multiple independent classifications.

For example, a solar panel may have a product classification, trade classification, energy classification, environmental classification and an organisation-specific procurement category.

### Illustrative multidimensional classification

Solar panel

Product

Electrical equipment

Trade

Applicable HS category

Energy

Solar energy equipment

Environmental

Renewable energy technology

Procurement

Organisation-defined equipment group

Accounting

Treatment determined by Accounting

The Classification crate must not force all information into a single universal hierarchy.

Different schemes serve different purposes.

### 14\. Classification assignments

Classification definitions and classification assignments are distinct.

A definition describes what a category means.

An assignment associates a particular subject with that category.

```rust
pub struct ClassificationAssignment {
    identity: AssignmentId,
    subject: SubjectReference,
    classification: ClassificationReference,
    method: AssignmentMethod,
    status: AssignmentStatus,
    evidence: EvidenceReference,
    effective_period: EffectivePeriod,
}
```

The subject reference must remain opaque to Classification.

The crate must not import Accounting accounts, Inventory products, employee records or ledger transactions merely to assign a classification.

The consuming domain owns the authoritative subject and assignment persistence.

### 14.1 Assignment methods

| Method       | Meaning                                        |
| ------------ | ---------------------------------------------- |
| Official     | Supplied by a recognised authority             |
| Declared     | Supplied by the subject or organisation        |
| Manual       | Assigned by an authorised user                 |
| Imported     | Obtained from an external system               |
| Rule-derived | Produced by deterministic classification rules |
| Mapped       | Derived through a correspondence table         |
| Suggested    | Proposed by Intelligence or another component  |
| Reviewed     | Confirmed through an authorised review process |

A suggested classification must not automatically become an officially confirmed classification.

### 15\. Classification resolution states

The crate shall return explicit outcomes.

| State               | Meaning                                                  |
| ------------------- | -------------------------------------------------------- |
| Resolved            | Valid classification established                         |
| Multiple candidates | More than one valid possibility                          |
| Ambiguous           | Available information cannot distinguish candidates      |
| Partial             | Only a broader or incomplete classification is available |
| Unknown             | Classification information is unavailable                |
| Unclassified        | Subject has not been assigned                            |
| Not applicable      | Scheme does not apply to the subject                     |
| Deprecated          | Classification has been superseded                       |
| Invalid             | Classification violates applicable constraints           |
| Conflicting         | Evidence supports incompatible classifications           |

Unknown, unclassified and not applicable must remain separate concepts.

### 16\. International classification crosswalks

Different countries classify industries and products differently.

Vimbai shall support correspondence tables between classification schemes.

Examples include ISIC to NACE, ISIC to NAICS, national industry classifications to ISIC, HS to CPC, HS to SITC and historical revisions to successor revisions.

Illustrative one-to-one, one-to-many and many-to-one relationships. Mappings do not necessarily establish exact equivalence.

The architecture must support:

| Mapping cardinality | Support |
| ------------------- | ------- |
| One-to-one          | Yes     |
| One-to-many         | Yes     |
| Many-to-one         | Yes     |
| Many-to-many        | Yes     |
| Conditional         | Yes     |
| Partial             | Yes     |
| Unmapped            | Yes     |

A mapping shall preserve its source revision, target revision, authority, effective period, evidence and limitations.

### 17\. Mapping semantics and information loss

A correspondence table must not imply that two classification systems are interchangeable.

For example, one classification may distinguish three manufacturing activities while another groups them together.

Mapping to the broader classification loses information.

Mapping back must not fabricate the original narrower category.

```rust
pub enum MappingRelation {
    Exact,
    Close,
    Broader,
    Narrower,
    Related,
    Partial,
    Unmapped,
}
```

Mapping resolution must explicitly communicate information loss, ambiguity and conditional requirements.

Chained mappings must not automatically inherit exact-equivalence claims from their individual relationships.

### 18\. Weighted classification mappings

Some statistical conversions require allocation weights.

Consider a hypothetical economic category mapped into three target categories.

### Illustrative classification allocation

Source category contains 1,000 statistical units.

Target category A

50%

Target category B

30%

Target category C

20%

Category A

500 units

Category B

300 units

Category C

200 units

Total allocated

1,000 units

Hypothetical weights for demonstration. Real allocations require an authoritative statistical or business basis.

Classification shall define and validate the allocation structure.

Statistics or the relevant consuming domain shall apply it to actual quantities or monetary values.

Allocation weights must use approved exact numeric representations.

The crate must not independently allocate ledger balances.

### 19\. Classification aggregation

Classification shall provide reusable grouping and traversal plans.

For example:

### Illustrative industry aggregation

Agriculture

450

Manufacturing

350

Services

200

Total statistical units

1,000

The crate shall provide membership relationships, roll-up plans, drill-down plans, category partitions and duplicate-membership detection.

The actual summation of financial amounts shall remain with Accounting, Analytics, Statistics or another appropriate consumer.

Overlapping categories must not accidentally produce double counting.

### 20\. Worldwide national classification coverage

Vimbai must support national classification systems from every documented jurisdiction.

| Region                         | Coverage requirement                  |
| ------------------------------ | ------------------------------------- |
| Africa                         | National and regional schemes         |
| Asia                           | National and regional schemes         |
| Europe                         | National and regional schemes         |
| North America                  | National and regional schemes         |
| South America                  | National and regional schemes         |
| Oceania                        | National and regional schemes         |
| Dependent territories          | Applicable local classifications      |
| Special administrative regions | Applicable classification systems     |
| International organisations    | Institutional classification schemes  |
| Historical jurisdictions       | Documented historical classifications |

For Zimbabwe, for example, Vimbai should accommodate authoritative national industrial, occupational, customs, public-finance and statistical classifications alongside applicable international standards.

The actual definitions must be obtained from authoritative sources rather than invented.

Geographical indexes shall reference canonical schemes rather than maintain duplicate copies of classification datasets.

### 21\. Informal and emerging economic activities

Vimbai must accommodate economic activities that do not fit neatly into established classification systems.

Examples include street trading, small-scale farming, community savings groups, traditional crafts, informal transport, subsistence production, barter, emerging digital services and new technological industries.

Where an authoritative classification exists, it should be available.

Where no adequate classification exists, Vimbai shall support a custom or provisional classification with explicit provenance.

Classification shall describe an activity without automatically establishing its legal status, tax treatment or accounting treatment.

### 22\. Custom classification infrastructure

Organisations must be able to establish independent classification schemes.

Examples include:

| Organisation               | Possible custom classifications      |
| -------------------------- | ------------------------------------ |
| Household                  | Household expenditure categories     |
| Community                  | Contribution and project categories  |
| Retailer                   | Merchandise departments              |
| Manufacturer               | Production and material groups       |
| Bank                       | Internal product categories          |
| Government                 | Administrative programme categories  |
| University                 | Research and departmental categories |
| International organisation | Programme and development categories |

Custom classifications must possess independent namespaces.

They shall not overwrite official international or national classifications.

Adding a custom category should not require recompiling Vimbai.

### 23\. Organisation and Book overlays

The registry shall support layered classification definitions.

International baseline

ISIC, CPC, HS and other schemes

National adaptation

Jurisdiction-specific definitions

Industry extension

Specialised economic vocabulary

Organisation overlay

Private classifications

Book overlay

Book-specific categories

Overlay resolution must be explicit and deterministic.

A private classification must not silently replace an official concept merely because both use the same code or label.

### 24\. Classification rules

The crate shall support deterministic, declarative classification rules.

Illustrative rule definition:

```json
{
  "rule_id": "organisation:activity-rule:001",
  "scheme": "organisation:activities",
  "revision": "1",
  "conditions": [
    {
      "field": "declared_activity",
      "operator": "equals",
      "value": "crop_production"
    }
  ],
  "result": {
    "concept": "agriculture.crop_production"
  }
}
```

The rule engine shall support approved predicates, explicit precedence, validation, conflict detection and structured explanations.

It must not execute arbitrary imported programs.

Rules requiring financial recognition, legal interpretation, tax calculations or security decisions shall remain with the relevant domain.

### 25\. Classification search and discovery

Users must be able to discover classifications without memorising codes.

### Illustrative classification search

Agriculture

Economic activity

Crop production

Economic activity

Manufacturing

Industry

Solar energy equipment

Product

Transport services

Service

Education expenditure

Government function

Software developer

Occupation

Household consumption

Statistical purpose

Demonstration vocabulary only; not an imported official classification dataset.

Search shall support exact codes, labels, synonyms, prefixes, translated names, descriptions, hierarchy filters, jurisdiction filters and revision filters.

Fuzzy search shall generate candidates rather than silently assign a classification.

### 26\. Historical classification preservation

Classification systems evolve over time.

A category may be renamed, split, merged, withdrawn or assigned a different code.

The original classification must remain recoverable.

A revised classification must not silently alter historical financial records or previously issued reports.

### 27\. Temporal classification semantics

Every classification definition and assignment shall support applicable temporal metadata.

| Temporal property           | Meaning                                |
| --------------------------- | -------------------------------------- |
| Publication date            | When the definition was published      |
| Effective date              | When the definition becomes applicable |
| Withdrawal date             | When it ceases to be applicable        |
| Knowledge time              | When Vimbai obtained the information   |
| Assignment date             | When the classification was assigned   |
| Effective assignment period | Period to which the assignment applies |
| Revision date               | When the definition changed            |
| Review date                 | When the assignment was reviewed       |

The Calendar crate shall supply temporal types and comparison operations.

Classification shall determine the applicability of its own definitions using those types.

### 28\. Localisation and multilingual classifications

The registry shall support classifications in every language for which reliable translations or authorised terminology are available.

A concept may possess multiple labels without becoming multiple concepts.

| Property               | Requirement                      |
| ---------------------- | -------------------------------- |
| Official label         | Preserve original terminology    |
| Translated label       | Language-specific representation |
| Alternative label      | Recognised synonym               |
| Regional terminology   | Local naming conventions         |
| Transliteration        | Search and display support       |
| Definition             | Meaning of the category          |
| Inclusion note         | Activities or objects included   |
| Exclusion note         | Activities or objects excluded   |
| Translation provenance | Source and verification status   |

Translations must not silently change classification semantics.

Machine-generated translations must be distinguishable from authoritative translations.

### 29\. Classification registry architecture

The registry shall support independently versioned schemes and immutable snapshots.

| Registry layer        | Responsibility                      |
| --------------------- | ----------------------------------- |
| Global baseline       | International classifications       |
| National registry     | Country-specific classifications    |
| Industry registry     | Specialist industry schemes         |
| Historical registry   | Withdrawn and previous revisions    |
| Licensed registry     | Authorised proprietary datasets     |
| Organisation registry | Private classifications             |
| Book registry         | Book-specific classifications       |
| Local registry        | Offline custom definitions          |
| Federated registry    | Independently administered packages |

Each snapshot shall contain sufficient information to identify the exact classification definitions and mappings used by a calculation or report.

### 30\. Registry completeness and data governance

Potential authoritative sources include:

| Authority                          | Relevant data                               |
| ---------------------------------- | ------------------------------------------- |
| United Nations Statistics Division | ISIC, CPC, SITC, BEC, COFOG, COICOP         |
| World Customs Organization         | Harmonized System                           |
| International Labour Organization  | ISCO                                        |
| UNESCO Institute for Statistics    | ISCED                                       |
| Eurostat                           | NACE, CPA and related classifications       |
| National statistical offices       | National classifications                    |
| National customs authorities       | Tariff nomenclatures                        |
| International Monetary Fund        | Government finance statistical categories   |
| FAO                                | Agricultural and resource classifications   |
| GS1                                | Applicable product classification standards |
| Other recognised authorities       | Specialist classifications                  |

The actual datasets must undergo source verification and licensing review before redistribution.

Proprietary datasets must not be bundled without appropriate rights.

Vimbai shall support independently installed licensed packages when redistribution is restricted.

### 31\. Offline-first operation

| Operation                             | Internet required?                |
| ------------------------------------- | --------------------------------- |
| Classification lookup                 | No                                |
| Code validation                       | No                                |
| Hierarchy traversal                   | No                                |
| Classification search                 | No                                |
| Local mapping resolution              | No                                |
| Historical classification lookup      | No                                |
| Custom classification creation        | No                                |
| Local rule evaluation                 | No                                |
| Local package import                  | No                                |
| Existing snapshot verification        | No, given required trust material |
| Retrieval of newly published datasets | Yes, unless imported offline      |

The Classification crate must not depend on a permanently available central Vimbai service.

Offline devices must be able to use installed classification packages independently.

### 32\. Authenticated classification updates

* Acquire classification data from an approved source.

* Verify provenance and redistribution rights.

* Validate schema, identities and code structures.

* Validate relationships, hierarchies and mappings.

* Compare the candidate with existing revisions.

* Build an immutable candidate snapshot.

* Verify integrity using approved security infrastructure.

* Activate through existing transactional storage infrastructure.

* Retain previous snapshots and recovery evidence.

A failed update must leave the previous valid registry available.

Updating an international classification must not require rewriting every organisation's private categories.

### 33\. Interoperability

The crate shall support relevant semantic and statistical interchange formats.

| Standard or format | Purpose                                         |
| ------------------ | ----------------------------------------------- |
| SKOS               | Knowledge organisation systems                  |
| RDF                | Semantic relationships                          |
| JSON-LD            | Linked structured data                          |
| SDMX               | Statistical code lists and exchange             |
| JSON               | Canonical structured interchange                |
| CSV                | Classification tables and correspondence tables |
| XML                | External classification exchange                |
| ISO 25964          | Thesaurus and vocabulary interoperability       |
| BCP 47             | Language references                             |

The crate shall not become a general-purpose RDF database, statistical exchange server or ontology reasoning platform.

Only classification-relevant interoperability belongs here.

### 34\. Accounting integration

The existing Accounting crate owns charts of accounts, financial recognition, account mappings, accounting policies and financial statements.

Classification may provide descriptive references for:

| Accounting use                | Classification responsibility                 |
| ----------------------------- | --------------------------------------------- |
| Industry reporting            | Industry codes                                |
| Expense categorisation        | Descriptive expenditure categories            |
| Government accounting         | Functional classification references          |
| Segment reporting             | Shared classification structures              |
| Statistical reporting         | Institutional sector references               |
| Cross-jurisdiction comparison | Classification correspondence                 |
| Account grouping              | Generic hierarchy contracts where appropriate |

Accounting shall retain:

* Asset, liability, equity, revenue and expense semantics.

* Normal debit and credit balances.

* Recognition and measurement rules.

* Accounting principles and policies.

* IFRS, IPSAS and national accounting treatment.

* Financial statement generation.

* Journal construction and posting decisions.

The generic Classification crate must not decide that a particular expenditure is an asset or an expense.

That decision requires accounting context.

### 35\. Ledger Core integration

Classification must not duplicate Ledger Core.

It shall not implement double-entry validation, ledger balancing, journal posting, hash chains, reversals, transaction ordering, financial transaction durability or ledger concurrency control.

A transaction may reference classifications through canonical identifiers.

```text
Transaction ID
    │
    ├── Financial journal information
    ├── Monetary amount
    ├── Effective date
    ├── Economic activity reference
    ├── Expenditure classification reference
    ├── Institutional sector reference
    └── Classification revision reference
```

The authoritative transaction remains with the appropriate ledger and storage components.

A classification correction must not directly mutate an immutable journal entry.

The consuming domain must apply its approved correction, annotation or reclassification procedure while preserving the original evidence.

### 36\. Commodity integration

The Commodities crate shall own commodity identities, physical specifications, grades, qualities and commodity-specific characteristics.

Classification shall provide reusable references to HS, CPC, SITC and other applicable classification schemes.

For example, maize may possess:

| Property                  | Owner                      |
| ------------------------- | -------------------------- |
| Commodity identity        | Commodities                |
| Commodity grade           | Commodities                |
| Moisture content          | Commodities and Units      |
| Quantity                  | Units and consuming domain |
| HS classification         | Classification             |
| CPC classification        | Classification             |
| Market price              | Market Data                |
| Inventory quantity        | Inventory                  |
| Financial carrying amount | Accounting                 |
| Journal record            | Ledger                     |

The commodity must not be independently defined as a new physical commodity inside every classification scheme.

### 37\. Financial Instruments integration

Financial Instruments shall own contractual instrument identities and characteristics.

Classification shall provide generic vocabulary and relationship infrastructure for financial instrument classifications.

| Responsibility                     | Owner                 |
| ---------------------------------- | --------------------- |
| Bond identity                      | Financial Instruments |
| Coupon terms                       | Financial Instruments |
| Maturity terms                     | Financial Instruments |
| Instrument-specific CFI validation | Financial Instruments |
| Generic classification hierarchy   | Classification        |
| Statistical instrument grouping    | Classification        |
| Interest calculation               | Financial Mathematics |
| Instrument valuation               | Valuation             |
| Accounting treatment               | Accounting            |
| Transaction recording              | Ledger                |

Financial instrument classifications must not independently determine contractual rights.

### 38\. Currency, Units, Jurisdiction and Calendar integration

| Foundation     | Integration boundary                                                        |
| -------------- | --------------------------------------------------------------------------- |
| Currency       | Currency identities and monetary classifications remain authoritative there |
| Units          | Measurement-unit identities and conversion semantics remain there           |
| Jurisdiction   | Classification schemes reference jurisdiction identities                    |
| Calendar       | Effective dates and historical temporal resolution                          |
| Standards      | General standard identity, publication and revision metadata                |
| Classification | Classification-specific concepts, hierarchies and mappings                  |

The existing specialist design documents must be reconciled so that each generic classification algorithm has one authoritative owner.

### 39\. Inventory and procurement integration

Classification shall enable products and services to be grouped according to standard or private procurement classifications.

It shall not own stock movements, warehouse locations, inventory quantities, purchase orders, supplier contracts, stock valuation or inventory costing.

A product may have a GTIN, SKU, commodity identity and multiple classification references simultaneously.

These identifiers serve different purposes and must not be conflated.

### 40\. Taxation and customs integration

Classification may supply product, trade and economic activity codes required by taxation and customs processes.

For example, a commodity's HS classification may be relevant when determining import duties.

However, the classification code alone does not establish the applicable tax or duty.

The responsible domain must consider the jurisdiction, origin, effective date, applicable exemptions, legal rules and transaction circumstances.

Classification shall not maintain an independent tax engine or tariff calculation engine.

### 41\. Government integration

Vimbai Government shall be able to associate financial information with multiple public-sector classifications.

### Illustrative government expenditure

### $100 million

Education

$35m

Health

$25m

Economic affairs

$20m

Social protection

$12m

Other functions

$8m

Hypothetical public expenditure grouped by government functions. Classification provides the grouping structure, not the financial totals.

Government expenditure may simultaneously possess functional, economic, administrative, programme, funding-source and geographical classifications.

The architecture must preserve these as independent dimensions.

### 42\. Analytics and Statistics integration

The existing Analytics benchmarking implementation can benefit from standard industry references.

For example, organisations operating in equivalent industries across different jurisdictions may be compared using validated classification crosswalks.

Classification shall provide industry membership and mapping evidence.

Analytics shall own benchmarking, performance comparisons and financial analysis.

Statistics shall own statistical estimation, weighting calculations, sampling and quantitative analysis.

Classification must not independently produce financial benchmarks.

### 43\. Security and access-control integration

Security may use classification references to describe resources or policy categories.

However, the Classification crate must not own security clearance levels, access permissions, role inheritance, ABAC policy evaluation or zero-trust enforcement.

A classification label must never grant access by itself.

Private classification definitions and assignments must remain subject to the existing authorisation and tenancy infrastructure.

### 44\. Vimbai Intelligence integration

Classification shall supply deterministic semantic knowledge to Vimbai Intelligence.

| Intelligence capability      | Classification contribution            |
| ---------------------------- | -------------------------------------- |
| Industry identification      | Valid industry candidates              |
| Product categorisation       | Standard product concepts              |
| Classification suggestions   | Search and mapping results             |
| Inconsistency detection      | Scheme and assignment validation       |
| Historical comparison        | Revision correspondence                |
| Duplicate category detection | Identity and synonym relationships     |
| Report categorisation        | Hierarchy and grouping plans           |
| Migration assistance         | Crosswalks and compatibility contracts |

Intelligence may recommend classifications using available evidence.

The recommendation must remain distinguishable from an authoritative assignment.

### 45\. Multimodal and OCR+ integration

OCR and multimodal infrastructure may extract product descriptions, industry codes, customs classifications, occupation names and expenditure categories from documents.

Classification shall provide candidate resolution and validation.

* OCR extracts the original description or code.

* Classification searches relevant schemes.

* Candidate classifications are returned with evidence.

* Ambiguity and mapping limitations are identified.

* The responsible domain or authorised user confirms the assignment.

Classification shall not perform OCR, image recognition or document extraction itself.

### 46\. Migration from other financial systems

Classification shall support migration from existing financial software, government systems, spreadsheets, handwritten books and proprietary classification systems.

The architecture must preserve the original external code, original label, source scheme, mapping method, target classification, mapping confidence and unresolved cases.

A migration must not silently discard categories that have no Vimbai equivalent.

Unmapped concepts shall remain recoverable until they are resolved or explicitly retained as custom classifications.

### 47\. Continuous reporting integration

Classification shall support historical and current grouping without requiring accounting-period closure.

A user should be able to request expenditure by category, revenue by industry, assets by descriptive class, procurement by product family or government expenditure by function at any supported reporting instant.

The Calendar crate supplies the reporting interval.

Classification supplies the grouping and mapping structure.

Accounting and Analytics supply the financial results.

A report must distinguish between the classifications originally recorded and a later restatement using a newer classification revision.

### 48\. Concurrency, scalability and resource management

| Requirement                 | Proposed architecture                   |
| --------------------------- | --------------------------------------- |
| Concurrent registry readers | Immutable snapshots                     |
| Concurrent updates          | Transactional snapshot activation       |
| Large taxonomies            | Indexed graph structures                |
| Deep hierarchies            | Iterative traversal                     |
| Large crosswalks            | Indexed correspondence lookup           |
| Millions of concepts        | Paginated and streaming access          |
| Multilingual search         | Version-aware search indexes            |
| Repeated lookups            | Resource-bounded caching                |
| Low-memory devices          | Selective package loading               |
| Distributed deployments     | Existing synchronisation infrastructure |
| Failed updates              | Recovery to verified snapshots          |
| Private registries          | Namespace and tenant isolation          |

No arbitrary hardcoded limits shall exist on the number of schemes, concepts, languages, revisions, mappings, dimensions or hierarchy levels.

Nevertheless, representation bounds, configurable resource budgets and security constraints must be enforced.

### 49\. Security requirements

| Threat                           | Required protection                      |
| -------------------------------- | ---------------------------------------- |
| Forged classification package    | Authenticated updates                    |
| Classification code collision    | Namespace-aware identities               |
| Malicious hierarchy cycles       | Structural validation                    |
| Excessively large imports        | Configurable resource budgets            |
| Malicious rule expressions       | Restricted declarative evaluation        |
| Historical tampering             | Immutable revisions                      |
| Unauthorised private definitions | Existing access controls                 |
| Cross-tenant contamination       | Namespace isolation                      |
| Misleading mappings              | Provenance and semantic validation       |
| Silent reclassification          | Explicit revision and correction records |
| Unicode spoofing                 | Scheme-aware validation and safe display |
| Failed registry activation       | Transactional recovery                   |
| Unlicensed dataset disclosure    | Licensing and distribution controls      |

All crate-owned Rust implementation shall enforce:

```rust
#![forbid(unsafe_code)]
```

Cryptographic algorithms, key management and authentication shall remain with approved shared infrastructure.

### 50\. Error architecture

```text
ClassificationError
├── UnknownScheme
├── UnknownSchemeRevision
├── UnknownConcept
├── UnknownConceptRevision
├── UnknownCode
├── UnknownNamespace
├── UnknownMapping
├── UnknownCrosswalk
├── UnknownDimension
├── InvalidScheme
├── InvalidConcept
├── InvalidCode
├── InvalidRelationship
├── InvalidHierarchy
├── InvalidAssignment
├── InvalidMapping
├── InvalidCrosswalk
├── InvalidAllocationWeight
├── InvalidRule
├── DuplicateCode
├── DuplicateIdentity
├── NamespaceConflict
├── HierarchyCycle
├── OrphanConcept
├── IncompatibleDimensions
├── AmbiguousClassification
├── AmbiguousMapping
├── UnmappedConcept
├── InformationLoss
├── ConflictingDefinitions
├── ConflictingAssignments
├── DeprecatedConcept
├── WithdrawnConcept
├── MissingReferenceData
├── StaleReferenceData
├── UnsupportedRevision
├── UnsupportedSchema
├── InvalidEffectivePeriod
├── LicensingRestriction
├── IntegrityFailure
├── SignatureVerificationFailure
├── RegistryUpdateRejected
├── ResourceBudgetExceeded
└── CompatibilityFailure
```

Errors shall be typed, machine-readable and localisable.

Missing classification information must not silently become a default category.

### 51\. Integration with every Vimbai Book

| Book                       | Classification capabilities                                    |
| -------------------------- | -------------------------------------------------------------- |
| Personal                   | Personal expenditure and economic activity categories          |
| Household                  | Household consumption classifications                          |
| Community                  | Contributions, projects and community activities               |
| Sole Trader                | Products, services and industry classifications                |
| Company                    | Industry, procurement, expenditure and segment classifications |
| Government                 | Functional, economic and programme classifications             |
| Financial Institution      | Financial sectors and instrument groupings                     |
| Nonprofit                  | Institutional and nonprofit purpose classifications            |
| International Organisation | Cross-jurisdiction statistical classifications                 |
| Future books               | Reusable classification contracts                              |

Adding a new Book must not require rewriting the Classification crate.

Basic classification recognition and validation shall remain independent of subscription entitlements.

### 52\. Migration of existing repository functionality

The existing implementations must be reconciled incrementally.

| Phase | Required work                                          |
| ----- | ------------------------------------------------------ |
| M1    | Complete repository-wide classification consumer audit |
| M2    | Reconcile existing architectural designs               |
| M3    | Establish canonical classification identities          |
| M4    | Establish acyclic Cargo dependencies                   |
| M5    | Implement scheme and concept contracts                 |
| M6    | Implement code validation                              |
| M7    | Implement taxonomy structures                          |
| M8    | Implement semantic relationships                       |
| M9    | Implement hierarchy traversal                          |
| M10   | Implement classification assignments                   |
| M11   | Implement multidimensional classification              |
| M12   | Implement mappings and crosswalks                      |
| M13   | Implement historical revisions                         |
| M14   | Implement registry snapshots                           |
| M15   | Implement classification search                        |
| M16   | Implement custom schemes                               |
| M17   | Acquire and verify international datasets              |
| M18   | Acquire and verify national datasets                   |
| M19   | Implement localisation                                 |
| M20   | Implement interoperability                             |
| M21   | Implement authenticated updates                        |
| M22   | Reconcile Accounting consumers                         |
| M23   | Reconcile Analytics benchmarking                       |
| M24   | Reconcile Commodities design                           |
| M25   | Reconcile Financial Instruments design                 |
| M26   | Reconcile Jurisdiction and Calendar integration        |
| M27   | Reconcile Inventory and procurement consumers          |
| M28   | Reconcile government and statistical consumers         |
| M29   | Reconcile storage and synchronisation contracts        |
| M30   | Remove superseded generic classification duplication   |
| M31   | Complete independent verification                      |

Existing account types and financial semantic rules must not be migrated merely because they are described as classifications.

Only genuinely reusable classification infrastructure should be consolidated.

### 53\. Testing and verification

### 53.1 Fundamental invariants

| Invariant            | Required guarantee                                      |
| -------------------- | ------------------------------------------------------- |
| Identity             | Classification references resolve unambiguously         |
| Code preservation    | Leading zeros and significant characters remain intact  |
| Hierarchy            | Prohibited cycles cannot enter valid hierarchies        |
| Relationships        | Relationship semantics remain explicit                  |
| Mapping              | Information loss is not concealed                       |
| Historical integrity | Previous revisions remain reproducible                  |
| Determinism          | Same inputs and revisions produce identical results     |
| Isolation            | Private classifications cannot overwrite public schemes |
| Aggregation          | Overlapping memberships cannot silently double count    |
| Provenance           | Authoritative definitions remain traceable              |
| Offline operation    | Installed classifications require no network            |
| Security             | Imported rules cannot execute arbitrary code            |

### 53.2 Required verification suites

| Suite            | Required verification                       |
| ---------------- | ------------------------------------------- |
| Identity         | Namespace and revision collisions           |
| Codes            | Leading zeros, separators and normalisation |
| Schemes          | Valid scheme definitions                    |
| Concepts         | Labels, descriptions and membership         |
| Taxonomy         | Trees, graphs and polyhierarchies           |
| Traversal        | Ancestors, descendants and reachability     |
| Relationships    | Direction and transitivity                  |
| Assignments      | Valid and conflicting assignments           |
| Dimensions       | Cardinality and compatibility               |
| Crosswalks       | All supported mapping cardinalities         |
| Allocation       | Exact weights and coverage                  |
| Historical       | Splits, merges and withdrawals              |
| Localisation     | Multilingual labels and fallback            |
| Search           | Exact, partial and ambiguous matches        |
| Rules            | Determinism and conflict resolution         |
| Registry         | Snapshot consistency                        |
| Integrity        | Invalid and forged packages                 |
| Recovery         | Failed update recovery                      |
| Compatibility    | Legacy classification preservation          |
| Interoperability | Import/export round trips                   |
| Concurrency      | Consistent concurrent readers               |
| Fuzz             | Malformed codes and datasets                |
| Property         | Structural and semantic invariants          |
| Scale            | Large registries and deep hierarchies       |
| Integration      | Existing Vimbai consumers                   |

### 54\. Acceptance targets

| Metric                                            | Target |
| ------------------------------------------------- | ------ |
| Approved baseline classification dataset coverage | 100%   |
| Approved historical revision coverage             | 100%   |
| Approved authoritative crosswalk coverage         | 100%   |
| Provenance for authoritative definitions          | 100%   |
| Preservation of canonical codes                   | 100%   |
| Duplicate canonical identities                    | 0      |
| Unauthorised namespace overwrites                 | 0      |
| Invalid hierarchical cycles                       | 0      |
| Silent mapping information loss                   | 0      |
| Silent historical reclassification                | 0      |
| Fabricated official classification codes          | 0      |
| Duplicate generic taxonomy engines                | 0      |
| Duplicate Ledger Core implementations             | 0      |
| Duplicate accounting recognition engines          | 0      |
| Unsafe crate-owned Rust                           | 0      |
| Arbitrary hardcoded classification-count limits   | 0      |

Coverage must be measured against identified, approved and legally usable datasets.

Absolute completeness across every undocumented private or historical classification cannot be guaranteed.

### 55\. Individual file documentation standards

Every implementation file shall possess an individual design contract reconciled with the repository's governing requirements.

| Section             | Required information               |
| ------------------- | ---------------------------------- |
| PURPOSE             | Reason for existence               |
| STATUS              | Implementation and readiness state |
| SCOPE               | Owned responsibilities             |
| NON_SCOPE           | Explicit exclusions                |
| PUBLIC_CONTRACTS    | Public interfaces and types        |
| DEPENDENCIES        | Permitted dependencies             |
| INVARIANTS          | Mandatory correctness properties   |
| DATA_MODEL          | Canonical representation           |
| ALGORITHMS          | Computational semantics            |
| SEMANTIC_RULES      | Classification interpretation      |
| TEMPORAL_SEMANTICS  | Historical and effective revisions |
| ERROR_SEMANTICS     | Failure behaviour                  |
| SECURITY            | Trust boundaries                   |
| CONCURRENCY         | Concurrent operation               |
| RESOURCE_MANAGEMENT | Computational constraints          |
| PROVENANCE          | Data and definition origins        |
| INTEROPERABILITY    | External representation            |
| COMPATIBILITY       | Existing consumer requirements     |
| VERIFICATION        | Required test evidence             |
| ACCEPTANCE_CRITERIA | Completion requirements            |
| FREEZE_CRITERIA     | Conditions for interface stability |

Empty modules, fabricated datasets, placeholder mappings and unimplemented algorithms shall not satisfy implementation acceptance.

### 56\. D4 design readiness checklist

### Classification design acceptance

0/36

### 0%

Complete repository governance reconciliation

Complete classification consumer audit

Canonical classification identities

Scheme and concept contracts

Code representation and validation

Generic taxonomy architecture

Semantic relationship contracts

Hierarchy traversal contracts

Multidimensional classification

Classification assignment contracts

Mapping semantics

Crosswalk infrastructure

Weighted allocation contracts

Aggregation and duplicate prevention

International classification coverage plan

National classification coverage plan

Custom classification infrastructure

Historical revision preservation

Multilingual localisation

Deterministic classification rules

Registry and snapshot architecture

Reference-data provenance

Dataset licensing verification

Authenticated updates and recovery

Offline operation

Accounting integration

Ledger Core non-duplication

Commodity integration

Financial Instruments integration

Jurisdiction and Calendar integration

Analytics and Statistics integration

Legacy migration contracts

Acyclic dependency verification

Individual file specifications

Complete verification specifications

Independent D4 assessment

Future acceptance checklist. Selecting an item does not constitute independent repository verification.

### 57\. Expanded common foundation architecture

Classification becomes the seventh specialist common foundation discussed so far.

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
│   └── tests/
│
├── jurisdiction/
│   ├── Cargo.toml
│   ├── JURISDICTION-DESIGN.md
│   ├── src/
│   ├── data/
│   └── tests/
│
├── calendar/
│   ├── Cargo.toml
│   ├── CALENDAR-DESIGN.md
│   ├── src/
│   ├── data/
│   └── tests/
│
├── classification/
│   ├── Cargo.toml
│   ├── CLASSIFICATION-DESIGN.md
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

This is the proposed expanded architecture, not the current implemented directory structure.

### 58\. Progress across the 15 proposed common foundations

Foundation design coverage, including this document

### 7 of 15

Currency

In repository

Financial Instruments

In repository

Units

In repository

Commodities

In repository

Jurisdiction

In repository

Calendar

In repository

Classification

Design drafted

Standards

Remaining

Market Data

Remaining

Valuation

Remaining

Financial Mathematics

Remaining

Actuarial

Remaining

Economic Events

Remaining

Contracts

Remaining

Statistics

Remaining

Design-document coverage: 46.7%. This is not implementation or production readiness.

### 59\. Overall foundation architecture

Classification

How is an economic concept categorised?

Calendar

When does an event occur?

Jurisdiction

Where and under which authority?

Currency

Which monetary denomination?

Money

What exact monetary amount?

Units

What quantity or measurement?

Commodities

Which physical resource or material?

Financial Instruments

Which contractual financial right or obligation?

Business domains

What economic activity occurred?

Accounting

How should it be financially recognised?

Ledger Core

How are authoritative recording invariants preserved?

### 60\. Repository verification and outstanding work

| Verification item                                      | Status                  |
| ------------------------------------------------------ | ----------------------- |
| Actual repository accessed                             | Verified                |
| Repository commit identified                           | Verified                |
| Common directory inspected                             | Verified                |
| Classification directory existence                     | Not present             |
| Existing common Cargo.toml                             | Fully inspected         |
| Existing common public interface                       | Substantially inspected |
| Existing Accounting chart                              | Partially inspected     |
| Existing Accounting standards implementation           | Partially inspected     |
| Existing Analytics benchmarking                        | Partially inspected     |
| Ledger Core public interface                           | Fully inspected         |
| Commodity design document                              | Partially inspected     |
| Financial Instruments design document                  | Partially inspected     |
| Jurisdiction design document                           | Partially inspected     |
| Complete repository-wide classification consumer audit | Outstanding             |
| Complete dependency reconciliation                     | Outstanding             |
| Authoritative classification datasets                  | Not yet acquired        |
| Dataset licensing verification                         | Outstanding             |
| Individual file design contracts                       | Outstanding             |
| D4 certification                                       | Not achieved            |
| Repository modifications                               | None                    |

The proposed package name, module hierarchy, registry model, mapping contracts, namespace structure and migration sequence are architectural decisions introduced in this design.

The complete repository governance document and all classification-related consumers were not fully inspected during this task. Consequently, this document is a comprehensive proposed architecture grounded in the inspected repository, rather than a frozen implementation specification.

### 61\. Ultimate objective

The `vimbai_classification` crate shall become Vimbai's universal economic classification infrastructure, capable of supporting every reliably documented international, national, regional, industrial, commercial, statistical and independently defined classification system.

It shall enable Vimbai to understand and organise economic information across countries, industries, organisations, languages, historical periods and financial systems without requiring fundamental architectural changes whenever a new classification is introduced.

Classification shall own reusable classification infrastructure; the respective domains shall own the meaning and consequences of their business decisions; Accounting shall own financial recognition; and Ledger Core shall retain authoritative financial recording invariants.


## Candidate 120: source-bound reconciliation (NotRun)

Pinned evidence: [rust/crates/common/classification/CLASSIFICATION-DESIGN.md](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/common/classification/CLASSIFICATION-DESIGN.md#L2145). The pinned Common owner narrative preserves the quoted ownership boundary. Archived file-level coverage counts are planned scope, not a declaration that each target is reconciled or runtime-tested; held paths stay open.

Reconciliation rule: A taxonomy crosswalk without allocation weights is unresolved, not a financial allocation rule. See [L02](CLASSIFICATION-ACCEPTANCE-172.md#l02) (proposed NotRun).

File-specific proposed acceptance (NotRun): L02: scheme X code A maps to scheme Y codes B and C without allocation weights; projection shows two candidate references and no duplicate amount totals.

Archived requirements retained below as proposed design, not runtime or coverage evidence.

### Rev172: Classification file-level implementation readiness

The pinned map contains 408 Rust paths. This overlay adds 408 scoped colocated contracts and preserves original source and design content. [Acceptance and compatibility](CLASSIFICATION-ACCEPTANCE-172.md) documents the qualified boundary; new acceptance is NotRun. All identified mapped paths are now covered. This area remains design-only. No source or workflow changed.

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
| FC-210 | `concepts/hierarchy.rs` | `taxonomy/directed_acyclic_graph.rs`, `taxonomy/polyhierarchy.rs`, `traversal/cycle_detection.rs`, `validation/hierarchy.rs` |
| FC-213 | `extensions/namespaces.rs` | `custom/extension.rs`, `identity/namespace.rs`, `validation/namespace.rs` |
| FC-215 | `history/retirement.rs` | `lifecycle/deprecation.rs`, `lifecycle/replacement.rs`, `lifecycle/withdrawal.rs`, `relationships/successor.rs` |
| FC-216 | `labels/localisation.rs` | `localisation/translated_label.rs`, `localisation/fallback.rs`, `concepts/preferred_label.rs` |
| FC-218 | `mappings/crosswalk.rs` | `crosswalks/crosswalk.rs`, `crosswalks/verification.rs`, `mappings/mapping.rs`, `mappings/mapping_cardinality.rs` |
| FC-221 | `schemes/identity.rs` | `identity/scheme_id.rs`, `identity/scheme_revision_id.rs`, `schemes/scheme.rs`, `schemes/revision.rs` |

### Decisions

| Question | Decision |
| --- | --- |
| One scheme or two | `relationships/` links concepts inside one scheme. `mappings/relations/` links concepts in different schemes. The names match but the meanings do not |
| Rules and search | The other half left their owner open. This design has `rules/` and `search/`, so they are here. Rules are data, never program code, and never decide how something is booked |
| Codes | Text, not numbers: `001` keeps its zeros. The same code in two editions is two references |

### Still open

- Many schemes are sold under licence (GICS, ICB and others). Each needs permission before its codes are shipped. No published scheme
  is bundled until the owner says which may be, and from which source.

### As built, 2026-12-28

The crate `vimbai_classification` exists with `identity`, `codes`, `schemes`, `concepts`, `relationships`, `registry`, `traversal`,
`assignments`, `classification`, `aggregation`, `mappings` and `crosswalks`. Every page of the crate says what was built and where it is
tested, where its subject lives, or why it was not built. The acceptance cases of [CLASSIFICATION-ACCEPTANCE-172.md](CLASSIFICATION-ACCEPTANCE-172.md)
are tests:

| Case | Test |
| --- | --- |
| L01, a code in two schemes is not answered by one of them silently | `a_code_in_two_schemes_is_not_answered_by_one_of_them_silently` in `src/registry/tests.rs` |
| L02, one source mapped to two targets without weights stays unresolved and is not counted twice | `one_source_mapped_to_two_targets_without_weights_stays_unresolved_and_is_counted_in_neither` in `src/crosswalks/crosswalk.rs` |
| L03, a renamed category keeps its old label in the old edition | `a_renamed_category_keeps_its_old_label_in_the_old_edition` in `src/registry/tests.rs`, and for a Book, `a_rename_from_a_day_leaves_earlier_days_as_they_were` in `rust/crates/domains/accounting/src/chart/hierarchy/tests.rs`; another Book sees none of the groups in `rust/apps/api-server/tests/account_groups_http.rs` |
| L04, a category of an unchecked scheme is not relied on | `a_category_of_an_unchecked_scheme_is_not_relied_on` in `src/registry/tests.rs` |

- The first user is the groups of a Book's chart of accounts, in `rust/crates/domains/accounting/src/chart/hierarchy/`: a Book makes its own
  groups, such as Current assets under Assets, each from a day, and puts each account in one group at a time. Each day's groups are an
  edition of the Book's own scheme `book/account-groups`, checked whole, so a loop or a repeated code is refused on every day it would hold.
  Totals on a day come from the trial balance, and each account counts once in each group above it. Over HTTP at
  `/accounting/account-groups`, and in the app as "Groups of accounts".
- A code is text and keeps its zeros. An edition is a label its publisher gave and is never invented. Suggestions are kept apart and never
  reported as settled.
- Not built, because nothing in Vimbai uses them yet or they wait for a published scheme: the published and national schemes, rules,
  search by words, other formats, updates, dimensions, signed lists and diagnostics as files. Weights in mappings plan; they never move money,
  and no amount is split here.
