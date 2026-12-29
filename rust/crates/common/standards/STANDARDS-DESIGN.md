**Status:** design specification. It is not evidence that anything described here is implemented. **Start with "How the two halves fit together", the last section.**

### VIMBAI — Universal Standards Infrastructure

### Comprehensive design document for `common/standards/`

The proposed `vimbai_standards` crate shall become Vimbai's authoritative common foundation for identifying, registering, discovering, referencing, versioning, validating and historically preserving international, national, regional, industrial, professional, technical, regulatory and organisation-specific standards.

Vimbai must be capable of operating across different accounting frameworks, financial systems, industries, jurisdictions, technologies and regulatory environments without being permanently tied to a particular country's standards or a single international standards organisation.

Introducing a new standard, revising an existing standard or adopting a national adaptation must not require rewriting the entire Vimbai system.

The Standards crate shall provide shared standards infrastructure without duplicating Accounting, Classification, Currency, Financial Instruments, Jurisdiction, Calendar, Units, Security, Ledger Core or other specialist components.

### 1\. Repository verification

I accessed the actual Vimbai repository through the Repository Manager and inspected its current common directory.

| Property                | Verified or proposed information                                        |
| ----------------------- | ----------------------------------------------------------------------- |
| Repository              | Benwellonedge28/Vimbai                                                  |
| Inspected commit        | f2e462d77dde04feb2930b63aeaa8e8ac1982336                                |
| Proposed directory      | rust/crates/common/standards/                                           |
| Proposed package        | vimbai_standards                                                        |
| Design document         | STANDARDS-DESIGN.md                                                     |
| Architecture layer      | Common foundation                                                       |
| Implementation          | Safe Rust                                                               |
| Target design readiness | D4                                                                      |
| Deployment              | Offline, mobile, desktop, cloud, self-hosted, distributed and federated |

### 1.1 Verified existing common directory

```text
rust/crates/common/
├── Cargo.toml
├── calendar/
│   └── CALENDAR-DESIGN.md
├── classification/
│   └── CLASSIFICATION-DESIGN.md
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

All seven previously discussed specialist common foundation design documents are now present in the repository, including Classification.

The `common/standards/` directory does not yet exist in the inspected commit. The seven preceding specialist directories contain design documents rather than independent Rust implementations.

[Inspect the verified common directory](https://github.com/Benwellonedge28/Vimbai/tree/f2e462d77dde04feb2930b63aeaa8e8ac1982336/rust/crates/common).

### 1.2 Verified existing standards-related implementation

The repository already contains standards-related functionality. The new crate must consolidate genuinely reusable infrastructure without replacing specialist implementations.

| Existing repository component                       | Verified responsibility                                                                                                 |
| --------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------- |
| domains/accounting/src/standards.rs                 | Accounting standards catalogue, Book-scoped configurations, account mappings, accounting policies and compliance checks |
| domains/accounting/assets/accounting-standards.json | Accounting framework definitions and selected requirements                                                              |
| common/src/iso_currencies.rs                        | ISO 4217 currency reference data                                                                                        |
| common/src/lib.rs                                   | Shared calculation and infrastructure helpers                                                                           |
| common/classification/CLASSIFICATION-DESIGN.md      | Proposed classification schemes, revisions, mappings and taxonomy infrastructure                                        |
| kernel/ledger-core/src/lib.rs                       | Double-entry validation, hash-chain integrity and reversal contracts                                                    |
| rust/Cargo.toml                                     | Existing Rust workspace membership and shared dependencies                                                              |
| AGENTS.md                                           | Repository-wide engineering constitution                                                                                |

The workspace currently uses Rust edition 2021. None of the seven proposed specialist common foundations is registered as an independent workspace member in the inspected manifest.

### 1.3 Existing accounting standards limitations

The inspected Accounting implementation documents a catalogue of fourteen accounting frameworks. Its current catalogue is embedded through:

```rust
const CATALOGUE: &str =
    include_str!("../assets/accounting-standards.json");
```

The inspected source and catalogue reveal several important architectural issues.

| Existing behaviour                                                           | Required improvement                                                |
| ---------------------------------------------------------------------------- | ------------------------------------------------------------------- |
| Standards catalogue embedded at compilation                                  | Support independently versioned reference-data packages             |
| Standards identified through string keys                                     | Introduce canonical, revision-aware references                      |
| Unknown standards can return empty requirement lists                         | Distinguish missing, unknown and genuinely empty requirements       |
| Compliance checks pass unless supplied validation results indicate otherwise | Require positive evidence before claiming compliance                |
| Previous compliance check history is replaced                                | Preserve historical assessment evidence in Compliance or Accounting |
| Catalogue uses JSON values internally                                        | Introduce validated, strongly typed contracts                       |
| Framework-level measurement and consolidation descriptions                   | Keep accounting-specific interpretation within Accounting           |
| Selected requirements have no validation rules                               | Distinguish documented requirements from implemented verification   |

The existing catalogue must not be interpreted as evidence that Vimbai fully implements every listed accounting framework.

For example, identifying IFRS 9 in a catalogue is different from implementing all applicable financial instrument recognition, classification, measurement, impairment and disclosure requirements.

### 1.4 Repository governance

The inspected portion of `AGENTS.md` establishes mandatory principles including financial correctness, privacy, security, offline-first operation, reproducibility, database neutrality, extensibility, backward compatibility, auditability, maintainability and operational resilience.

The Standards design must preserve these principles.

Repository evidence:

* [Accounting standards implementation](https://github.com/Benwellonedge28/Vimbai/blob/f2e462d77dde04feb2930b63aeaa8e8ac1982336/rust/crates/domains/accounting/src/standards.rs)

* [Accounting standards catalogue](https://github.com/Benwellonedge28/Vimbai/blob/f2e462d77dde04feb2930b63aeaa8e8ac1982336/rust/crates/domains/accounting/assets/accounting-standards.json)

* [ISO currency implementation](https://github.com/Benwellonedge28/Vimbai/blob/f2e462d77dde04feb2930b63aeaa8e8ac1982336/rust/crates/common/src/iso_currencies.rs)

* [Workspace manifest](https://github.com/Benwellonedge28/Vimbai/blob/f2e462d77dde04feb2930b63aeaa8e8ac1982336/rust/Cargo.toml)

* [Ledger Core](https://github.com/Benwellonedge28/Vimbai/blob/f2e462d77dde04feb2930b63aeaa8e8ac1982336/rust/crates/kernel/ledger-core/src/lib.rs)

* [Repository engineering constitution](https://github.com/Benwellonedge28/Vimbai/blob/f2e462d77dde04feb2930b63aeaa8e8ac1982336/AGENTS.md)

### 2\. Institutional purpose

The Standards crate shall provide Vimbai with a universal infrastructure for understanding which standards exist, who issued them, what versions are available, when they apply, how they relate to other standards and which Vimbai components support them.

It shall answer questions such as:

* Which standards govern a particular economic activity?

* Which edition of a standard applied on a historical date?

* Has a standard been amended, withdrawn or replaced?

* Which jurisdiction has adopted a particular standard?

* Does a national adaptation differ from its international counterpart?

* Which requirements are mandatory, recommended or optional?

* Which requirements has Vimbai implemented and independently verified?

* Which standards can be used together?

* Which requirements conflict?

* What evidence supports a particular standards reference?

* Can an organisation establish its own standards and implementation profiles?

The Standards crate shall become the authoritative source of standards identity, metadata, relationships, lifecycle and reference contracts, rather than a universal engine that attempts to execute every standard.

### 3\. Fundamental design objectives

| Objective            | Mandatory requirement                                        |
| -------------------- | ------------------------------------------------------------ |
| Universality         | Support reliably documented standards worldwide              |
| Independence         | No dependency on consuming business domains                  |
| Extensibility        | Introduce standards without rewriting the foundation         |
| Sovereignty          | Support independently administered standards registries      |
| Offline-first        | Installed standards remain available without internet        |
| Historical integrity | Preserve previous editions and amendments                    |
| Determinism          | Identical inputs and snapshots produce identical resolutions |
| Interoperability     | Support international and national frameworks                |
| Transparency         | Clearly distinguish supported and unsupported requirements   |
| Traceability         | Every authoritative definition has provenance                |
| Localisation         | Support multilingual metadata                                |
| Scalability          | No arbitrary limits on standards or requirements             |
| Security             | Authenticate imported reference-data packages                |
| Resilience           | Failed updates cannot destroy valid registries               |
| Modularity           | Prevent duplication across specialist crates                 |
| Privacy              | Protect private organisational standards                     |
| Licensing            | Respect intellectual property and distribution rights        |
| Longevity            | Support future standards and institutional changes           |
| Safety               | Safe Rust throughout crate-owned implementation              |

### 4\. Architectural responsibility boundaries

### 4.1 Responsibility ownership

| Responsibility                           | Authoritative component                              |
| ---------------------------------------- | ---------------------------------------------------- |
| Standard identities                      | Standards                                            |
| Standards issuing bodies                 | Standards, referencing Jurisdiction where applicable |
| Standard editions and revisions          | Standards                                            |
| Publication metadata                     | Standards                                            |
| Amendment and corrigendum references     | Standards                                            |
| Normative requirement references         | Standards                                            |
| Standards relationships                  | Standards                                            |
| Generic applicability metadata           | Standards                                            |
| Adoption and endorsement metadata        | Standards                                            |
| Implementation capability descriptions   | Standards                                            |
| Standards cross-reference infrastructure | Standards                                            |
| Standards licensing metadata             | Standards                                            |
| Accounting principles and recognition    | Accounting                                           |
| IFRS calculation algorithms              | Existing IFRS calculation components                 |
| Financial statement generation           | Accounting and Reporting                             |
| Compliance assessments                   | Compliance and relevant domains                      |
| Audit evidence and assurance             | Audit and Assurance                                  |
| Classification schemes and codes         | Classification                                       |
| Currency definitions                     | Currency                                             |
| Measurement definitions                  | Units                                                |
| Financial instrument definitions         | Financial Instruments                                |
| Commodity specifications                 | Commodities                                          |
| Legal jurisdiction identities            | Jurisdiction                                         |
| Calendar calculations                    | Calendar                                             |
| Security enforcement                     | Security and access-control components               |
| Cryptographic algorithms                 | Approved security infrastructure                     |
| Tax legislation interpretation           | Taxation                                             |
| Financial transaction recording          | Ledger Core and Ledger Services                      |
| Database persistence                     | Storage infrastructure                               |
| Data synchronisation                     | Offline Sync                                         |

### 4.2 Conceptual architecture

Consuming Vimbai components

Accounting · Taxation · Compliance · Audit · Reporting · Security · Financial Instruments · Currency · Classification

### vimbai_standards

Identity

Authorities

Editions

Requirements

Applicability

Adoption

Relationships

Profiles

Capabilities

Registry

Provenance

Lifecycle

Approved foundation contracts

Shared identifiers · Temporal types · Jurisdiction references · Integrity interfaces

### 4.3 Dependency direction

The Standards crate shall be a low-level common foundation.

It must not import Accounting, Compliance, Audit, Ledger Core or other business domains.

Currency, Classification, Financial Instruments, Units and other foundations may consume canonical standards references.

Where two foundations need each other's identities, the architecture must establish an acyclic dependency arrangement through independent reference contracts.

Circular Cargo dependencies are prohibited.

### 5\. Universal standards coverage

Vimbai shall accommodate standards across the entire economic and technological environment.

| Standards family               | Examples                                            |
| ------------------------------ | --------------------------------------------------- |
| Financial accounting           | IFRS, IAS, national GAAP                            |
| Public-sector accounting       | IPSAS, national public-sector frameworks            |
| Islamic finance                | AAOIFI standards                                    |
| Auditing                       | ISA, ISSAI                                          |
| Assurance                      | ISAE, ISRE                                          |
| Professional ethics            | IESBA standards                                     |
| Sustainability                 | IFRS Sustainability Disclosure Standards, GRI, ESRS |
| Financial reporting            | XBRL, Inline XBRL                                   |
| Economic statistics            | SNA, GFS, SEEA                                      |
| Currency                       | ISO 4217                                            |
| Financial instruments          | ISO 6166, ISO 10962                                 |
| Financial messaging            | ISO 20022                                           |
| Industrial classification      | ISIC, NACE, NAICS                                   |
| International trade            | HS, SITC, Incoterms                                 |
| Measurement                    | SI, UCUM                                            |
| Quality management             | ISO 9001                                            |
| Environmental management       | ISO 14001                                           |
| Information security           | ISO/IEC 27001                                       |
| Privacy                        | ISO/IEC 27701                                       |
| Risk management                | ISO 31000                                           |
| Business continuity            | ISO 22301                                           |
| Compliance management          | ISO 37301                                           |
| Asset management               | ISO 55000 family                                    |
| Occupational health and safety | ISO 45001                                           |
| Records management             | ISO 15489                                           |
| Digital accessibility          | WCAG                                                |
| Internet technologies          | IETF RFCs                                           |
| Cryptography                   | Applicable NIST and ISO standards                   |
| Data exchange                  | W3C and OASIS standards                             |
| National standards             | Standards issued or adopted by national authorities |
| Private standards              | Industry and organisation-specific standards        |
| Future standards               | Independently registered definitions                |

This catalogue represents intended coverage, not verified implementation or certification.

### 6\. Standards authorities

The crate shall support standards issued by recognised international, national, regional and professional institutions.

| Authority                  | Relevant standards                               |
| -------------------------- | ------------------------------------------------ |
| IASB                       | IFRS and IAS                                     |
| ISSB                       | Sustainability disclosure standards              |
| IPSASB                     | International public-sector accounting standards |
| FASB                       | US accounting standards                          |
| GASB                       | US governmental accounting standards             |
| IAASB                      | Auditing and assurance standards                 |
| IESBA                      | Professional ethics standards                    |
| INTOSAI                    | Public-sector auditing standards                 |
| AAOIFI                     | Islamic financial standards                      |
| ISO                        | International standards                          |
| IEC                        | Electrotechnical standards                       |
| ITU                        | Telecommunications standards                     |
| IEEE                       | Engineering and technology standards             |
| W3C                        | Web standards                                    |
| IETF                       | Internet standards                               |
| OASIS                      | Structured information standards                 |
| NIST                       | Technical and security standards                 |
| UN Statistics Division     | Economic and statistical frameworks              |
| IMF                        | Macroeconomic statistical frameworks             |
| WCO                        | Customs nomenclature                             |
| GS1                        | Identification and supply-chain standards        |
| BIPM                       | International measurement infrastructure         |
| National standards bodies  | National standards and adaptations               |
| Professional organisations | Specialist professional requirements             |
| Organisations              | Independently established private standards      |

Authorities may merge, change names, transfer responsibilities or cease operations.

Their historical identities must remain resolvable.

### 7\. Comprehensive proposed directory structure

The following is the proposed expansion of `rust/crates/common/standards/`.

All files and directories below are implementation targets rather than existing repository files.

```text
rust/crates/common/standards/
│
├── Cargo.toml
├── README.md
├── STANDARDS-DESIGN.md
├── CHANGELOG.md
│
├── src/
│   ├── lib.rs
│   ├── error.rs
│   │
│   ├── identity/
│   │   ├── mod.rs
│   │   ├── standard_id.rs
│   │   ├── family_id.rs
│   │   ├── authority_id.rs
│   │   ├── edition_id.rs
│   │   ├── revision_id.rs
│   │   ├── publication_id.rs
│   │   ├── amendment_id.rs
│   │   ├── requirement_id.rs
│   │   ├── clause_id.rs
│   │   ├── interpretation_id.rs
│   │   ├── profile_id.rs
│   │   ├── adoption_id.rs
│   │   ├── mapping_id.rs
│   │   ├── capability_id.rs
│   │   ├── snapshot_id.rs
│   │   ├── namespace.rs
│   │   └── external_identifier.rs
│   │
│   ├── authorities/
│   │   ├── mod.rs
│   │   ├── authority.rs
│   │   ├── authority_type.rs
│   │   ├── authority_scope.rs
│   │   ├── issuing_body.rs
│   │   ├── publishing_body.rs
│   │   ├── maintenance_agency.rs
│   │   ├── endorsement_body.rs
│   │   ├── accreditation_reference.rs
│   │   ├── jurisdiction_reference.rs
│   │   ├── authority_relationship.rs
│   │   ├── historical_authority.rs
│   │   └── verification.rs
│   │
│   ├── families/
│   │   ├── mod.rs
│   │   ├── family.rs
│   │   ├── series.rs
│   │   ├── collection.rs
│   │   ├── framework.rs
│   │   ├── family_membership.rs
│   │   └── family_revision.rs
│   │
│   ├── definitions/
│   │   ├── mod.rs
│   │   ├── standard.rs
│   │   ├── designation.rs
│   │   ├── title.rs
│   │   ├── abstract_metadata.rs
│   │   ├── purpose.rs
│   │   ├── scope.rs
│   │   ├── exclusions.rs
│   │   ├── standard_type.rs
│   │   ├── normative_status.rs
│   │   ├── publication_status.rs
│   │   ├── document_reference.rs
│   │   └── standard_reference.rs
│   │
│   ├── editions/
│   │   ├── mod.rs
│   │   ├── edition.rs
│   │   ├── revision.rs
│   │   ├── version_label.rs
│   │   ├── edition_reference.rs
│   │   ├── edition_comparison.rs
│   │   ├── edition_resolution.rs
│   │   ├── consolidated_edition.rs
│   │   └── edition_history.rs
│   │
│   ├── publications/
│   │   ├── mod.rs
│   │   ├── publication.rs
│   │   ├── publication_date.rs
│   │   ├── publication_identifier.rs
│   │   ├── document_location.rs
│   │   ├── language_edition.rs
│   │   ├── official_source.rs
│   │   ├── document_digest.rs
│   │   └── publication_history.rs
│   │
│   ├── structure/
│   │   ├── mod.rs
│   │   ├── document_structure.rs
│   │   ├── part.rs
│   │   ├── chapter.rs
│   │   ├── section.rs
│   │   ├── clause.rs
│   │   ├── subclause.rs
│   │   ├── paragraph.rs
│   │   ├── appendix.rs
│   │   ├── annex.rs
│   │   ├── footnote_reference.rs
│   │   ├── table_reference.rs
│   │   ├── figure_reference.rs
│   │   └── structural_locator.rs
│   │
│   ├── requirements/
│   │   ├── mod.rs
│   │   ├── requirement.rs
│   │   ├── requirement_reference.rs
│   │   ├── requirement_type.rs
│   │   ├── normative_level.rs
│   │   ├── obligation.rs
│   │   ├── prohibition.rs
│   │   ├── recommendation.rs
│   │   ├── permission.rs
│   │   ├── condition.rs
│   │   ├── exception.rs
│   │   ├── alternative.rs
│   │   ├── requirement_group.rs
│   │   ├── requirement_revision.rs
│   │   ├── evidence_expectation.rs
│   │   └── verification_reference.rs
│   │
│   ├── terminology/
│   │   ├── mod.rs
│   │   ├── term_reference.rs
│   │   ├── definition_reference.rs
│   │   ├── normative_definition.rs
│   │   ├── informative_definition.rs
│   │   ├── terminology_scope.rs
│   │   └── terminology_mapping.rs
│   │
│   ├── references/
│   │   ├── mod.rs
│   │   ├── normative_reference.rs
│   │   ├── informative_reference.rs
│   │   ├── dated_reference.rs
│   │   ├── undated_reference.rs
│   │   ├── clause_reference.rs
│   │   ├── external_reference.rs
│   │   ├── reference_resolution.rs
│   │   └── unresolved_reference.rs
│   │
│   ├── relationships/
│   │   ├── mod.rs
│   │   ├── relationship.rs
│   │   ├── relationship_type.rs
│   │   ├── supersedes.rs
│   │   ├── replaces.rs
│   │   ├── amends.rs
│   │   ├── corrects.rs
│   │   ├── supplements.rs
│   │   ├── depends_on.rs
│   │   ├── interprets.rs
│   │   ├── adopts.rs
│   │   ├── derives_from.rs
│   │   ├── equivalent_to.rs
│   │   ├── conflicts_with.rs
│   │   └── relationship_validation.rs
│   │
│   ├── amendments/
│   │   ├── mod.rs
│   │   ├── amendment.rs
│   │   ├── corrigendum.rs
│   │   ├── addendum.rs
│   │   ├── supplement.rs
│   │   ├── amendment_scope.rs
│   │   ├── amendment_sequence.rs
│   │   ├── affected_requirements.rs
│   │   ├── effective_amendments.rs
│   │   └── consolidation_plan.rs
│   │
│   ├── interpretations/
│   │   ├── mod.rs
│   │   ├── interpretation.rs
│   │   ├── interpretation_authority.rs
│   │   ├── interpretation_scope.rs
│   │   ├── implementation_guidance.rs
│   │   ├── explanatory_material.rs
│   │   ├── frequently_asked_questions.rs
│   │   ├── authoritative_status.rs
│   │   └── interpretation_history.rs
│   │
│   ├── lifecycle/
│   │   ├── mod.rs
│   │   ├── proposal.rs
│   │   ├── consultation.rs
│   │   ├── draft.rs
│   │   ├── approval.rs
│   │   ├── publication.rs
│   │   ├── effective_date.rs
│   │   ├── early_adoption.rs
│   │   ├── transition.rs
│   │   ├── amendment.rs
│   │   ├── reaffirmation.rs
│   │   ├── deprecation.rs
│   │   ├── withdrawal.rs
│   │   ├── replacement.rs
│   │   └── lifecycle_history.rs
│   │
│   ├── applicability/
│   │   ├── mod.rs
│   │   ├── applicability_context.rs
│   │   ├── applicability_rule.rs
│   │   ├── applicability_result.rs
│   │   ├── applicability_status.rs
│   │   ├── jurisdiction_scope.rs
│   │   ├── entity_scope.rs
│   │   ├── industry_scope.rs
│   │   ├── activity_scope.rs
│   │   ├── reporting_scope.rs
│   │   ├── temporal_scope.rs
│   │   ├── exemption_reference.rs
│   │   ├── exclusion.rs
│   │   ├── conditional_applicability.rs
│   │   ├── missing_context.rs
│   │   └── explanation.rs
│   │
│   ├── adoption/
│   │   ├── mod.rs
│   │   ├── adoption_record.rs
│   │   ├── adoption_authority.rs
│   │   ├── adoption_status.rs
│   │   ├── adoption_method.rs
│   │   ├── adoption_scope.rs
│   │   ├── endorsement.rs
│   │   ├── incorporation_reference.rs
│   │   ├── national_adaptation.rs
│   │   ├── regional_adaptation.rs
│   │   ├── partial_adoption.rs
│   │   ├── modified_adoption.rs
│   │   ├── adoption_exception.rs
│   │   ├── adoption_transition.rs
│   │   └── adoption_history.rs
│   │
│   ├── profiles/
│   │   ├── mod.rs
│   │   ├── profile.rs
│   │   ├── profile_revision.rs
│   │   ├── profile_scope.rs
│   │   ├── baseline.rs
│   │   ├── included_standards.rs
│   │   ├── excluded_standards.rs
│   │   ├── optional_requirements.rs
│   │   ├── mandatory_requirements.rs
│   │   ├── permitted_alternatives.rs
│   │   ├── profile_inheritance.rs
│   │   ├── profile_composition.rs
│   │   ├── profile_validation.rs
│   │   └── profile_resolution.rs
│   │
│   ├── precedence/
│   │   ├── mod.rs
│   │   ├── precedence_rule.rs
│   │   ├── authority_precedence.rs
│   │   ├── explicit_override.rs
│   │   ├── specificity.rs
│   │   ├── conflict.rs
│   │   ├── conflict_set.rs
│   │   ├── resolution_context.rs
│   │   ├── resolution_result.rs
│   │   └── unresolved_conflict.rs
│   │
│   ├── mappings/
│   │   ├── mod.rs
│   │   ├── standard_mapping.rs
│   │   ├── edition_mapping.rs
│   │   ├── requirement_mapping.rs
│   │   ├── mapping_revision.rs
│   │   ├── mapping_relation.rs
│   │   ├── mapping_evidence.rs
│   │   ├── equivalence.rs
│   │   ├── partial_equivalence.rs
│   │   ├── difference.rs
│   │   ├── gap.rs
│   │   ├── mapping_resolution.rs
│   │   └── mapping_validation.rs
│   │
│   ├── capabilities/
│   │   ├── mod.rs
│   │   ├── capability.rs
│   │   ├── capability_manifest.rs
│   │   ├── component_reference.rs
│   │   ├── component_version.rs
│   │   ├── requirement_support.rs
│   │   ├── implementation_status.rs
│   │   ├── supported_scope.rs
│   │   ├── unsupported_scope.rs
│   │   ├── implementation_limitation.rs
│   │   ├── verification_evidence.rs
│   │   ├── verification_status.rs
│   │   ├── capability_composition.rs
│   │   ├── capability_resolution.rs
│   │   └── coverage_report.rs
│   │
│   ├── conformance/
│   │   ├── mod.rs
│   │   ├── conformance_claim.rs
│   │   ├── conformance_scope.rs
│   │   ├── conformance_profile.rs
│   │   ├── conformance_status.rs
│   │   ├── assessment_reference.rs
│   │   ├── certification_reference.rs
│   │   ├── attestation_reference.rs
│   │   ├── evidence_reference.rs
│   │   └── claim_validation.rs
│   │
│   ├── standards_families/
│   │   ├── mod.rs
│   │   │
│   │   ├── accounting/
│   │   │   ├── mod.rs
│   │   │   ├── ifrs.rs
│   │   │   ├── ias.rs
│   │   │   ├── ifric.rs
│   │   │   ├── sic.rs
│   │   │   ├── ifrs_for_smes.rs
│   │   │   ├── ipsas.rs
│   │   │   ├── national_gaap.rs
│   │   │   ├── fasb_asc.rs
│   │   │   ├── gasb.rs
│   │   │   └── aaoifi.rs
│   │   │
│   │   ├── auditing_assurance/
│   │   │   ├── mod.rs
│   │   │   ├── isa.rs
│   │   │   ├── issai.rs
│   │   │   ├── isae.rs
│   │   │   ├── isre.rs
│   │   │   ├── isqm.rs
│   │   │   └── professional_ethics.rs
│   │   │
│   │   ├── sustainability/
│   │   │   ├── mod.rs
│   │   │   ├── issb.rs
│   │   │   ├── gri.rs
│   │   │   ├── esrs.rs
│   │   │   └── emissions_reporting.rs
│   │   │
│   │   ├── economic_statistics/
│   │   │   ├── mod.rs
│   │   │   ├── sna.rs
│   │   │   ├── gfs.rs
│   │   │   ├── seea.rs
│   │   │   └── balance_of_payments.rs
│   │   │
│   │   ├── financial/
│   │   │   ├── mod.rs
│   │   │   ├── financial_messaging.rs
│   │   │   ├── instrument_identification.rs
│   │   │   ├── banking_standards.rs
│   │   │   ├── market_standards.rs
│   │   │   └── prudential_frameworks.rs
│   │   │
│   │   ├── reporting/
│   │   │   ├── mod.rs
│   │   │   ├── xbrl.rs
│   │   │   ├── inline_xbrl.rs
│   │   │   ├── sdmx.rs
│   │   │   └── electronic_reporting.rs
│   │   │
│   │   ├── management/
│   │   │   ├── mod.rs
│   │   │   ├── quality.rs
│   │   │   ├── environmental.rs
│   │   │   ├── risk.rs
│   │   │   ├── compliance.rs
│   │   │   ├── asset_management.rs
│   │   │   └── business_continuity.rs
│   │   │
│   │   ├── security_privacy/
│   │   │   ├── mod.rs
│   │   │   ├── information_security.rs
│   │   │   ├── privacy.rs
│   │   │   ├── cryptography.rs
│   │   │   ├── digital_identity.rs
│   │   │   └── security_frameworks.rs
│   │   │
│   │   ├── technical/
│   │   │   ├── mod.rs
│   │   │   ├── iso.rs
│   │   │   ├── iec.rs
│   │   │   ├── ieee.rs
│   │   │   ├── ietf.rs
│   │   │   ├── w3c.rs
│   │   │   ├── oasis.rs
│   │   │   └── accessibility.rs
│   │   │
│   │   └── specialist/
│   │       ├── mod.rs
│   │       ├── measurement_references.rs
│   │       ├── currency_references.rs
│   │       ├── classification_references.rs
│   │       ├── commodity_references.rs
│   │       └── jurisdiction_references.rs
│   │
│   ├── national/
│   │   ├── mod.rs
│   │   ├── national_standard.rs
│   │   ├── national_authority.rs
│   │   ├── jurisdiction_reference.rs
│   │   ├── national_designation.rs
│   │   ├── international_equivalent.rs
│   │   ├── national_deviation.rs
│   │   ├── national_extension.rs
│   │   └── national_history.rs
│   │
│   ├── custom/
│   │   ├── mod.rs
│   │   ├── custom_standard.rs
│   │   ├── custom_authority.rs
│   │   ├── custom_requirement.rs
│   │   ├── custom_profile.rs
│   │   ├── industry_standard.rs
│   │   ├── organisation_standard.rs
│   │   ├── book_standard.rs
│   │   ├── template.rs
│   │   └── validation.rs
│   │
│   ├── historical/
│   │   ├── mod.rs
│   │   ├── historical_standard.rs
│   │   ├── historical_edition.rs
│   │   ├── historical_requirement.rs
│   │   ├── historical_adoption.rs
│   │   ├── historical_profile.rs
│   │   ├── historical_capability.rs
│   │   ├── effective_period.rs
│   │   ├── knowledge_time.rs
│   │   └── historical_resolution.rs
│   │
│   ├── localisation/
│   │   ├── mod.rs
│   │   ├── language_reference.rs
│   │   ├── translated_title.rs
│   │   ├── translated_metadata.rs
│   │   ├── translated_requirement_reference.rs
│   │   ├── official_translation.rs
│   │   ├── unofficial_translation.rs
│   │   ├── translation_provenance.rs
│   │   └── fallback.rs
│   │
│   ├── discovery/
│   │   ├── mod.rs
│   │   ├── standard_discovery.rs
│   │   ├── authority_discovery.rs
│   │   ├── family_discovery.rs
│   │   ├── edition_discovery.rs
│   │   ├── jurisdiction_discovery.rs
│   │   ├── applicable_standards.rs
│   │   ├── capability_discovery.rs
│   │   └── related_standards.rs
│   │
│   ├── search/
│   │   ├── mod.rs
│   │   ├── query.rs
│   │   ├── designation_search.rs
│   │   ├── title_search.rs
│   │   ├── authority_search.rs
│   │   ├── requirement_search.rs
│   │   ├── filters.rs
│   │   ├── ranking.rs
│   │   ├── pagination.rs
│   │   └── search_result.rs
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
│   │   │   ├── standard_index.rs
│   │   │   ├── authority_index.rs
│   │   │   ├── designation_index.rs
│   │   │   ├── edition_index.rs
│   │   │   ├── requirement_index.rs
│   │   │   ├── jurisdiction_index.rs
│   │   │   ├── relationship_index.rs
│   │   │   ├── capability_index.rs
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
│   │       ├── international.rs
│   │       ├── national.rs
│   │       ├── industry.rs
│   │       ├── organisation.rs
│   │       ├── book.rs
│   │       ├── local.rs
│   │       ├── federated.rs
│   │       └── resolution.rs
│   │
│   ├── validation/
│   │   ├── mod.rs
│   │   ├── identity.rs
│   │   ├── authority.rs
│   │   ├── standard.rs
│   │   ├── edition.rs
│   │   ├── publication.rs
│   │   ├── requirement.rs
│   │   ├── document_structure.rs
│   │   ├── references.rs
│   │   ├── relationships.rs
│   │   ├── amendment.rs
│   │   ├── adoption.rs
│   │   ├── applicability.rs
│   │   ├── profile.rs
│   │   ├── mapping.rs
│   │   ├── capability.rs
│   │   ├── temporal.rs
│   │   ├── registry.rs
│   │   └── validation_report.rs
│   │
│   ├── provenance/
│   │   ├── mod.rs
│   │   ├── source_reference.rs
│   │   ├── source_authority.rs
│   │   ├── source_document.rs
│   │   ├── source_locator.rs
│   │   ├── acquisition_record.rs
│   │   ├── verification_status.rs
│   │   ├── evidence.rs
│   │   ├── source_conflict.rs
│   │   └── source_history.rs
│   │
│   ├── licensing/
│   │   ├── mod.rs
│   │   ├── license_reference.rs
│   │   ├── copyright_reference.rs
│   │   ├── distribution_rights.rs
│   │   ├── reproduction_rights.rs
│   │   ├── translation_rights.rs
│   │   ├── access_restriction.rs
│   │   ├── licensed_package.rs
│   │   └── license_validation.rs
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
│   │   ├── standards_metadata.rs
│   │   ├── oscal_metadata.rs
│   │   ├── document_reference.rs
│   │   ├── import.rs
│   │   └── export.rs
│   │
│   ├── compatibility/
│   │   ├── mod.rs
│   │   ├── legacy_standard_key.rs
│   │   ├── legacy_catalogue.rs
│   │   ├── legacy_requirement.rs
│   │   ├── legacy_profile.rs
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
│       ├── missing_standards.rs
│       ├── unresolved_references.rs
│       ├── conflicting_requirements.rs
│       ├── outdated_editions.rs
│       ├── missing_adoptions.rs
│       ├── unsupported_requirements.rs
│       ├── incomplete_capabilities.rs
│       ├── licensing_issues.rs
│       └── diagnostic.rs
│
├── data/
│   ├── README.md
│   │
│   ├── authorities/
│   │   ├── international/
│   │   ├── regional/
│   │   ├── national/
│   │   ├── professional/
│   │   └── historical/
│   │
│   ├── accounting/
│   │   ├── ifrs/
│   │   │   ├── editions/
│   │   │   ├── amendments/
│   │   │   ├── interpretations/
│   │   │   ├── requirements_metadata/
│   │   │   └── transition_metadata/
│   │   ├── ias/
│   │   ├── ifrs_for_smes/
│   │   ├── ipsas/
│   │   ├── aaoifi/
│   │   ├── us_gaap/
│   │   └── national_gaap/
│   │
│   ├── auditing_assurance/
│   │   ├── isa/
│   │   ├── issai/
│   │   ├── isae/
│   │   ├── isre/
│   │   └── ethics/
│   │
│   ├── sustainability/
│   │   ├── issb/
│   │   ├── gri/
│   │   ├── esrs/
│   │   └── national/
│   │
│   ├── economic_statistics/
│   │   ├── sna/
│   │   ├── gfs/
│   │   ├── seea/
│   │   └── national/
│   │
│   ├── financial/
│   │   ├── messaging/
│   │   ├── banking/
│   │   ├── prudential/
│   │   └── market/
│   │
│   ├── reporting/
│   │   ├── xbrl/
│   │   ├── sdmx/
│   │   └── national/
│   │
│   ├── management/
│   │   ├── quality/
│   │   ├── environmental/
│   │   ├── risk/
│   │   ├── compliance/
│   │   ├── asset_management/
│   │   └── continuity/
│   │
│   ├── security_privacy/
│   │   ├── information_security/
│   │   ├── privacy/
│   │   ├── cryptography/
│   │   └── identity/
│   │
│   ├── technical/
│   │   ├── iso/
│   │   ├── iec/
│   │   ├── ieee/
│   │   ├── ietf/
│   │   ├── w3c/
│   │   └── oasis/
│   │
│   ├── adoptions/
│   │   ├── africa/
│   │   ├── asia/
│   │   ├── europe/
│   │   ├── north_america/
│   │   ├── south_america/
│   │   ├── oceania/
│   │   └── international/
│   │
│   ├── mappings/
│   │   ├── inter_standard/
│   │   ├── inter_edition/
│   │   ├── requirement/
│   │   └── national_adaptations/
│   │
│   ├── profiles/
│   │   ├── international/
│   │   ├── national/
│   │   ├── industry/
│   │   └── templates/
│   │
│   ├── capability_schemas/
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
│   ├── authority_model/
│   ├── standards_model/
│   ├── edition_model/
│   ├── requirements_model/
│   ├── applicability_model/
│   ├── adoption_model/
│   ├── profile_model/
│   ├── capability_model/
│   ├── conformance_model/
│   ├── historical_model/
│   ├── international_standards/
│   ├── national_standards/
│   ├── licensing/
│   ├── data_governance/
│   ├── interoperability/
│   ├── security/
│   ├── migration/
│   ├── verification/
│   └── file_specifications/
│
├── tests/
│   ├── identity/
│   ├── authorities/
│   ├── families/
│   ├── definitions/
│   ├── editions/
│   ├── publications/
│   ├── structure/
│   ├── requirements/
│   ├── references/
│   ├── relationships/
│   ├── amendments/
│   ├── interpretations/
│   ├── lifecycle/
│   ├── applicability/
│   ├── adoption/
│   ├── profiles/
│   ├── precedence/
│   ├── mappings/
│   ├── capabilities/
│   ├── conformance/
│   ├── national/
│   ├── custom/
│   ├── historical/
│   ├── localisation/
│   ├── discovery/
│   ├── search/
│   ├── registry/
│   ├── validation/
│   ├── provenance/
│   ├── licensing/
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
    ├── standard_lookup.rs
    ├── edition_resolution.rs
    ├── requirement_lookup.rs
    ├── applicability_resolution.rs
    ├── adoption_resolution.rs
    ├── relationship_traversal.rs
    ├── profile_resolution.rs
    ├── capability_resolution.rs
    ├── registry_loading.rs
    └── concurrent_readers.rs
```

### 7.1 Structural requirements

The proposed structure shall not require a Rust implementation for every individual standard.

Standard-specific Rust modules shall exist only where specialised metadata parsing, designation validation or interoperability behaviour is necessary.

Adding another ISO standard, national accounting framework or professional standard should ordinarily involve adding validated reference data.

The `standards_families/` modules must not become independent accounting, auditing, taxation or security engines.

### 8\. Canonical identity architecture

Every standard must possess a permanent identity independent of its title, edition or publication year.

| Identifier       | Responsibility                                              |
| ---------------- | ----------------------------------------------------------- |
| StandardId       | Permanent standard identity                                 |
| StandardFamilyId | Related standards collection                                |
| AuthorityId      | Issuing or maintaining authority                            |
| EditionId        | Published edition                                           |
| RevisionId       | Immutable metadata or document revision                     |
| PublicationId    | Particular publication                                      |
| AmendmentId      | Amendment identity                                          |
| RequirementId    | Stable requirement identity where continuity is established |
| ClauseId         | Structural clause identity                                  |
| InterpretationId | Interpretation identity                                     |
| AdoptionId       | Jurisdictional adoption record                              |
| ProfileId        | Standards implementation profile                            |
| CapabilityId     | Declared implementation capability                          |
| SnapshotId       | Immutable registry snapshot                                 |

External designations must not be treated as globally unique.

A designation may be reused, renamed or assigned different meanings by different authorities.

### 9\. Canonical Rust contracts

The following illustrates proposed contracts rather than existing Rust types.

```rust
#![forbid(unsafe_code)]

pub struct StandardReference {
    standard: StandardId,
    edition: EditionId,
    revision: RevisionId,
}

pub struct StandardDefinition {
    identity: StandardId,
    authority: AuthorityId,
    designation: StandardDesignation,
    title: LocalisedTitle,
    family: StandardFamilyId,
    scope: StandardScope,
    provenance: SourceReference,
}

pub struct StandardEdition {
    identity: EditionId,
    standard: StandardId,
    version: EditionLabel,
    publication: PublicationReference,
    lifecycle: EditionLifecycle,
    effective_period: EffectivePeriod,
}

pub struct RequirementReference {
    standard: StandardReference,
    requirement: RequirementId,
    locator: StructuralLocator,
}
```

Constructors shall validate applicable invariants.

Authoritative internal representations must not depend on unrestricted JSON values.

Serialisation and deserialisation must preserve identities, revision information and unknown extension fields according to the approved schema compatibility policy.

### 10\. Standards versus editions versus requirements

These concepts must remain separate.

Standard family

International Financial Reporting Standards

Individual standard

IFRS 9 — Financial Instruments

Earlier edition

Historically applicable requirements

Later edition

Revised requirements and amendments

Requirement references

Recognition · Classification · Measurement · Impairment · Disclosure

A standard's identity must not change merely because a new edition is published.

However, a materially changed requirement must receive a new immutable revision, and its relationship to earlier requirements must be explicitly documented.

### 11\. Standards designation infrastructure

The crate shall support designations such as:

```text
IFRS 9
IAS 21
IPSAS 41
ISO 4217
ISO/IEC 27001:2022
ISO 20022
RFC 9110
ASC 606
WCAG 2.2
ORG:FINANCIAL-CONTROLS:001
```

Designation parsing must be authority-aware.

A publication year must not automatically be interpreted as an effective date.

A version label must not be assumed to follow semantic versioning.

Standards may use years, numbered editions, revision letters, publication identifiers or other authority-defined version structures.

### 12\. Standards document structure

Standards can contain complex nested document structures.

```text
Standard
├── Part
│   ├── Chapter
│   │   ├── Section
│   │   │   ├── Clause
│   │   │   │   ├── Subclause
│   │   │   │   ├── Paragraph
│   │   │   │   ├── Requirement
│   │   │   │   └── Reference
│   │   │   └── Supplementary material
│   │   └── Definitions
│   └── Appendices
├── Normative annexes
├── Informative annexes
└── Bibliographic references
```

The structure must support arbitrary documented nesting, subject to configurable resource budgets.

Not every standard follows the same document organisation.

Clause identifiers must preserve their original formatting and source location.

### 13\. Normative requirement architecture

The crate shall distinguish normative obligations from informative guidance.

| Requirement type | Meaning                                                        |
| ---------------- | -------------------------------------------------------------- |
| Mandatory        | Requirement that must be satisfied within its applicable scope |
| Prohibition      | Behaviour that is expressly prohibited                         |
| Recommendation   | Recommended behaviour                                          |
| Permission       | Permitted behaviour                                            |
| Conditional      | Applies when specified conditions are satisfied                |
| Alternative      | One of multiple permitted approaches                           |
| Exception        | Explicitly permitted departure                                 |
| Informative      | Explanatory material rather than a normative obligation        |
| Unknown          | Normative status has not been established                      |

Words such as SHALL, MUST, SHOULD and MAY must be interpreted according to the relevant authority's drafting conventions.

The crate must not assume every standards organisation uses identical normative language.

### 13.1 Requirement contract

```rust
pub struct StandardRequirement {
    identity: RequirementId,
    reference: RequirementReference,
    normative_level: NormativeLevel,
    applicability: ApplicabilityReference,
    exceptions: Vec<ExceptionReference>,
    provenance: SourceReference,
}
```

The contract shall support references to licensed documents without requiring Vimbai to redistribute their full text.

### 14\. Normative and informative references

A standard may depend on other standards.

For example, a technical specification may contain normative references to character encoding, date representation or information security standards.

The crate shall distinguish:

| Reference                   | Resolution behaviour                               |
| --------------------------- | -------------------------------------------------- |
| Dated normative reference   | Resolve the explicitly referenced edition          |
| Undated normative reference | Resolve according to the issuing authority's rules |
| Informative reference       | Preserve explanatory relationship                  |
| Clause reference            | Resolve a particular document location             |
| Historical reference        | Preserve the referenced historical edition         |
| Unresolved reference        | Return an explicit unresolved state                |

An undated reference must not automatically resolve to the newest edition unless the governing reference rules permit it.

### 15\. Standards lifecycle

* Proposal and development

* Consultation or exposure draft

* Approval by issuing authority

* Official publication

* Effective date or permitted early adoption

* Applicable transition arrangements

* Amendment, correction or reaffirmation

* Withdrawal or replacement

* Permanent historical preservation

Not all authorities use every lifecycle stage.

The lifecycle model must support authority-specific processes and unknown historical information.

Draft standards must never silently become mandatory production requirements.

### 16\. Amendments, corrigenda and consolidated editions

The crate must distinguish between a complete new edition and a change to an existing edition.

| Change               | Meaning                                                          |
| -------------------- | ---------------------------------------------------------------- |
| Amendment            | Changes specified requirements                                   |
| Corrigendum          | Corrects published material                                      |
| Addendum             | Adds supplementary material                                      |
| Interpretation       | Explains application within an established authority scope       |
| Consolidated edition | Incorporates identified changes                                  |
| Replacement          | Supersedes a previous standard or edition                        |
| Reaffirmation        | Confirms continued validity without necessarily changing content |

Amendment resolution shall preserve the exact set of amendments applicable to a particular date and context.

The crate must not construct an unofficial consolidated document and represent it as an authoritative publication.

### 17\. Historical and temporal architecture

Every standard may have several distinct dates.

| Date                     | Meaning                                           |
| ------------------------ | ------------------------------------------------- |
| Approval date            | Authority approved the standard                   |
| Publication date         | Standard was published                            |
| Effective date           | Standard becomes applicable                       |
| Early adoption date      | Earliest permitted adoption                       |
| Mandatory adoption date  | Adoption becomes mandatory in a specified context |
| Transition period        | Transitional arrangements apply                   |
| Amendment effective date | Amendment becomes applicable                      |
| Withdrawal date          | Standard ceases to apply prospectively            |
| Knowledge time           | Vimbai obtained or verified the information       |
| Assessment date          | Implementation or conformance was assessed        |

Calendar shall supply the approved temporal primitives.

Standards shall own the meaning of its own temporal applicability metadata.

### 17.1 Bitemporal resolution

Vimbai must support both:

* What standard applied to an event at a particular historical date.

* What information about that standard was available to Vimbai when the original decision was made.

This distinction enables historical reproduction even when a later correction changes the understanding of an earlier requirement.

### 18\. Standards applicability

A published standard does not necessarily apply to every organisation.

Applicability may depend on jurisdiction, entity type, economic activity, reporting period, industry, public accountability, contractual commitments, regulatory status and explicit exemptions.

```rust
pub struct ApplicabilityContext {
    jurisdiction: JurisdictionReference,
    entity: EntityScopeReference,
    activity: ActivityReference,
    effective_at: EffectiveInstant,
    reporting_scope: ReportingScope,
}
```

The actual reference types must be reconciled with the approved common foundation contracts.

### 18.1 Applicability outcomes

| Outcome                  | Meaning                                           |
| ------------------------ | ------------------------------------------------- |
| Applicable               | Established applicability within supplied context |
| Not applicable           | Established exclusion                             |
| Conditionally applicable | Additional conditions must be evaluated           |
| Optional                 | Permitted but not mandatory                       |
| Exempt                   | A documented exemption applies                    |
| Transitional             | Transition provisions may apply                   |
| Conflicting              | Applicable sources disagree                       |
| Indeterminate            | Available evidence is insufficient                |
| Unsupported              | Required applicability logic is unavailable       |

Standards shall resolve declared metadata and structural conditions.

Accounting, Taxation, Compliance and other domains shall make specialist applicability decisions where interpretation is necessary.

### 19\. National adoption and endorsement

International publication and national adoption are different events.

A standard may be published internationally but adopted later, modified locally, applied only to certain entities or not adopted at all.

International standard

Jurisdiction A

Identical adoption

Jurisdiction B

Modified adoption

Jurisdiction C

Partial adoption

Jurisdiction D

No established adoption

Illustrative adoption relationships, not actual jurisdictional determinations.

The crate shall support national endorsements, incorporation by reference, modified adoption, delayed adoption, partial adoption, exemptions and adoption withdrawal.

National modifications must retain explicit references to the original international edition.

### 20\. Worldwide jurisdictional coverage

The Standards crate must accommodate standards issued or adopted throughout Africa, Asia, Europe, North America, South America, Oceania, dependent territories, special administrative regions and international organisations.

For Zimbabwe, for example, the registry should support authoritative information concerning applicable financial reporting frameworks, public-sector standards, national standards issued by the Standards Association of Zimbabwe and relevant regulatory adoption instruments.

The actual legal applicability of each framework must be established from authoritative evidence.

The crate must not assume that every organisation within Zimbabwe—or any other country—uses the same reporting framework.

### 21\. Standards profiles

A standards profile defines a particular combination of standards and requirements for a specified purpose.

Examples include:

| Profile                       | Potential scope                                          |
| ----------------------------- | -------------------------------------------------------- |
| Personal bookkeeping          | Applicable personal recordkeeping requirements           |
| Small business                | Applicable simplified financial reporting framework      |
| Publicly accountable company  | Applicable full financial reporting framework            |
| Government                    | Public-sector reporting and statistical requirements     |
| Islamic financial institution | Applicable Islamic financial and regulatory requirements |
| Multinational organisation    | Multiple jurisdictional reporting profiles               |
| Information security          | Selected security standards and controls                 |
| Sustainability reporting      | Applicable sustainability disclosure frameworks          |
| Internal governance           | Organisation-specific requirements                       |

Profiles must be versioned and composable.

A profile may reference standards from multiple authorities without merging their identities.

A Book type alone must not determine the legally applicable reporting framework.

### 22\. Simultaneous standards support

An organisation may need to operate under multiple standards simultaneously.

Organisation

Financial reporting

Applicable IFRS or national GAAP

Tax reporting

Jurisdiction-specific requirements

Sustainability

Applicable disclosure framework

Statistical reporting

Applicable national or international framework

Internal governance

Organisation-specific standards

Information security

Applicable security standards

Vimbai must not force all organisational operations into one universal standard.

The Standards crate supplies the applicable references and profiles.

Each consuming domain determines how to implement the relevant requirements.

### 23\. Standards precedence and conflicts

Conflicts between standards must be represented explicitly.

Possible conflicts include differences between international and national requirements, contractual and regulatory requirements, earlier and later editions, general and specialist requirements, or organisation policies and mandatory external obligations.

The crate shall support:

| Contract          | Responsibility                                |
| ----------------- | --------------------------------------------- |
| PrecedenceRule    | Explicit, sourced precedence relationship     |
| ConflictSet       | Collection of conflicting requirements        |
| ResolutionContext | Context required to assess a conflict         |
| ResolutionResult  | Resolved or unresolved outcome                |
| OverrideReference | Documented authority for a permitted override |

There must be no universal hardcoded rule that international standards always override national standards, or that the newest standard always overrides an older one.

Where precedence requires legal or professional interpretation, the conflict must be returned to the responsible domain or authorised reviewer.

### 24\. Standards mappings and equivalence

Vimbai shall support correspondence between different standards and editions.

Examples include IFRS and national GAAP, IFRS and IPSAS, earlier and later editions of a security standard, and international standards and national adaptations.

Exact correspondence

Partial correspondence

A mapping must distinguish exact equivalence, partial equivalence, broader requirements, narrower requirements, conflicting requirements and unmapped requirements.

Compliance with one standard must not automatically imply compliance with another.

Generic graph and mapping primitives should be shared with Classification where appropriate, rather than implemented twice.

### 25\. Implementation capability registry

This shall be one of the most important responsibilities of the Standards crate.

Vimbai must distinguish knowing about a standard from implementing it.

| Implementation state   | Meaning                                    |
| ---------------------- | ------------------------------------------ |
| Registered             | Standard metadata exists                   |
| Analysed               | Requirements have been identified          |
| Designed               | Implementation design exists               |
| Partially implemented  | Some requirements are implemented          |
| Implemented            | Declared scope has implementation          |
| Tested                 | Relevant tests have been executed          |
| Independently verified | Supporting independent verification exists |
| Unsupported            | No implementation exists                   |
| Deprecated             | Implementation is no longer maintained     |

These states must be supported by evidence.

The registry must not allow a component to claim complete standards support simply because a corresponding module or catalogue entry exists.

### 25.1 Capability contract

```rust
pub struct ImplementationCapability {
    component: ComponentReference,
    component_version: ComponentVersion,
    requirement: RequirementReference,
    status: ImplementationStatus,
    supported_scope: SupportedScope,
    limitations: Vec<ImplementationLimitation>,
    evidence: Vec<VerificationEvidenceReference>,
}
```

Each consuming component shall publish its own capability manifest.

Standards shall validate, index and resolve those manifests.

### 26\. Requirement-level coverage

An organisation must be able to determine which parts of a standard Vimbai supports.

Hypothetical standard implementation coverage

### 65% verified

Independently verified

65%

Implemented, not independently verified

15%

Partially implemented

10%

Unsupported

10%

Illustrative figures only. Actual Vimbai standards coverage has not been measured here.

Coverage calculations must identify the applicable requirement set, scope, edition, exclusions and verification basis.

A percentage alone must not be represented as a professional compliance conclusion.

Some requirements may be mandatory prerequisites whose failure prevents a conformance claim regardless of overall percentage.

### 27\. Conformance, certification and compliance boundaries

These concepts must remain separate.

| Concept                     | Meaning                                                              |
| --------------------------- | -------------------------------------------------------------------- |
| Standards support           | Vimbai has relevant implementation capabilities                      |
| Implementation verification | Evidence shows specified behaviour works                             |
| Conformance                 | Specified requirements have been satisfied within a declared scope   |
| Organisational compliance   | Organisation meets applicable obligations                            |
| Certification               | Formal certification issued under an applicable certification scheme |
| Audit opinion               | Professional conclusion issued through an audit engagement           |

Standards shall represent claims, scope, evidence references and verification metadata.

Compliance shall perform applicable compliance assessments.

Audit and Assurance shall own professional assessment and assurance workflows.

Vimbai must never automatically claim that an organisation is IFRS-compliant, ISO-certified or independently audited merely because the corresponding standard exists in the registry.

### 28\. Accounting standards integration

The Standards crate shall provide canonical references for accounting frameworks, including:

| Framework     | Intended reference coverage                      |
| ------------- | ------------------------------------------------ |
| IFRS          | International Financial Reporting Standards      |
| IAS           | International Accounting Standards               |
| IFRIC         | Applicable interpretations                       |
| SIC           | Historical interpretations                       |
| IFRS for SMEs | Applicable editions and amendments               |
| IPSAS         | International Public Sector Accounting Standards |
| US GAAP       | Applicable FASB references                       |
| GASB          | Governmental accounting references               |
| AAOIFI        | Islamic financial accounting standards           |
| National GAAP | Applicable national frameworks                   |

Accounting shall retain ownership of recognition, measurement, derecognition, presentation, disclosure, consolidation, accounting policies, charts of accounts and journal construction.

The Standards crate must not contain accounting algorithms for depreciation, impairment, revenue recognition, leases, effective interest or financial statement preparation.

### 29\. Accounting principles ownership

Fundamental accounting principles must not be relocated into a generic Standards engine.

| Responsibility                              | Owner                                          |
| ------------------------------------------- | ---------------------------------------------- |
| Accrual accounting behaviour                | Accounting                                     |
| Going concern assessment                    | Accounting and relevant professional workflows |
| Materiality application                     | Accounting and Audit                           |
| Prudence and neutrality                     | Accounting                                     |
| Substance over form                         | Accounting                                     |
| Consistency                                 | Accounting                                     |
| Recognition criteria                        | Accounting                                     |
| Measurement basis selection                 | Accounting                                     |
| Double-entry invariants                     | Ledger Core                                    |
| References to authoritative principles      | Standards                                      |
| Historical editions of principle references | Standards                                      |

Standards may identify the authoritative framework and relevant paragraph.

Accounting shall implement the principle.

### 30\. IFRS implementation example

Consider a company purchasing a bond.

* Financial Instruments identifies the bond and its contractual characteristics.

* Currency identifies the denomination.

* Standards resolves the relevant IFRS edition and requirement references.

* Accounting evaluates the applicable recognition and classification requirements.

* Financial calculation components calculate required amounts.

* Accounting constructs the financial journal.

* Ledger Core validates authoritative recording invariants.

* Reporting produces the applicable statements and disclosures.

* Compliance and Audit assess relevant evidence.

The Standards crate participates without owning the bond, its valuation, accounting treatment or ledger transaction.

### 31\. Ledger Core non-duplication

The existing Ledger Core exposes double-entry, hash-chain and reversal functionality.

The Standards crate shall not implement any of the following:

| Responsibility             | Ownership                             |
| -------------------------- | ------------------------------------- |
| Journal entry validation   | Ledger Core                           |
| Debit and credit balancing | Ledger Core                           |
| Exact monetary posting     | Existing Money and ledger contracts   |
| Ledger hash chains         | Ledger Core                           |
| Reversals                  | Ledger Core                           |
| Transaction ordering       | Ledger infrastructure                 |
| Transaction atomicity      | Ledger and storage infrastructure     |
| Transaction durability     | Storage infrastructure                |
| Ledger recovery            | Ledger and storage infrastructure     |
| Financial idempotency      | Ledger and application infrastructure |

A financial operation may retain references to the applicable standard, edition, requirement, accounting policy and capability manifest.

Those references provide traceability.

They must not make the Standards registry responsible for authoritative financial recording.

A standards update must never silently modify a previously recorded journal entry.

### 32\. Integration with the other common foundations

| Foundation            | Standards integration                                       |
| --------------------- | ----------------------------------------------------------- |
| Currency              | ISO 4217 publication and edition references                 |
| Financial Instruments | ISIN, CFI, FISN and other standards metadata                |
| Units                 | SI, UCUM and measurement standards references               |
| Commodities           | Commodity specification standards references                |
| Jurisdiction          | Issuing authority and adoption jurisdiction references      |
| Calendar              | Effective dates and temporal applicability                  |
| Classification        | Classification standard identities and publication metadata |
| Market Data           | Market-data interchange standards                           |
| Valuation             | Applicable valuation framework references                   |
| Financial Mathematics | Financial calculation methodology references                |
| Actuarial             | Actuarial standards references                              |
| Economic Events       | Applicable event representation standards                   |
| Contracts             | Contractual standards references                            |
| Statistics            | Statistical methodology references                          |

The preceding seven specialist designs must be reconciled with this architecture.

For example, Currency owns the actual ISO 4217 currency catalogue, while Standards owns the identity, publication metadata and lifecycle references for ISO 4217 itself.

The two crates must not maintain competing currency catalogues.

### 33\. Taxation and regulatory integration

Standards may contain references to regulatory frameworks, technical filing specifications and national reporting requirements.

However, legislation, regulation and voluntary standards are not identical.

The crate must preserve their distinct authority and legal status.

Taxation shall retain ownership of tax rates, exemptions, tax calculations, taxable events, filing obligations and jurisdiction-specific tax interpretation.

Standards shall not become a universal legislative database or legal decision engine.

### 34\. Security and privacy integration

Standards may provide references to information security, privacy and cryptographic standards.

For example:

| Standard or framework        | Specialist implementation owner        |
| ---------------------------- | -------------------------------------- |
| ISO/IEC 27001                | Security and organisational compliance |
| ISO/IEC 27701                | Privacy governance                     |
| ISO 22301                    | Operational resilience                 |
| NIST security frameworks     | Security and Compliance                |
| Cryptographic specifications | Approved cryptographic infrastructure  |
| Digital identity standards   | Identity infrastructure                |

The Standards crate must not implement authentication, authorisation, cryptographic algorithms, key management, zero-trust decisions or RBAC/ABAC enforcement.

A standards reference is not a security permission.

### 35\. Reporting and XBRL integration

Standards shall provide versioned references to financial reporting taxonomies and exchange specifications.

Reporting shall own the construction and validation of actual reports.

Classification may supply reusable taxonomy infrastructure where appropriate.

The specialist reporting implementation shall own XBRL-specific semantics, dimensional validation, presentation relationships, calculation relationships and filing rules.

Standards must not duplicate an XBRL processing engine.

### 36\. Government and public-sector integration

Vimbai Government must accommodate multiple public-sector frameworks.

| Framework                          | Purpose                                |
| ---------------------------------- | -------------------------------------- |
| IPSAS                              | Public-sector financial reporting      |
| GFS                                | Government finance statistics          |
| SNA                                | National economic accounts             |
| ISSAI                              | Public-sector auditing                 |
| COFOG                              | Classification of government functions |
| SEEA                               | Environmental-economic accounting      |
| National public finance frameworks | Jurisdiction-specific requirements     |

The Standards crate shall provide canonical framework references and adoption metadata.

Classification shall provide applicable classification schemes.

Accounting shall own public-sector accounting behaviour.

Statistics shall own statistical transformations and calculations.

Government-specific components shall own budgetary, administrative and public-finance processes.

### 37\. Continuous financial reporting

Standards must support Vimbai's objective of producing financial statements and reports at any supported minute, hour, day, month or year without requiring artificial accounting-period closure.

When a user requests a historical report, the system must resolve the applicable standards profile and edition for that reporting context.

For example:

| Reporting request              | Required resolution                                  |
| ------------------------------ | ---------------------------------------------------- |
| Current management report      | Applicable current management profile                |
| Historical financial statement | Historically applicable accounting edition           |
| Restated historical statement  | Explicit restatement profile                         |
| Comparative financial report   | Applicable comparative reporting requirements        |
| Government statistical report  | Applicable statistical framework                     |
| Multi-jurisdiction report      | Relevant standards profiles for each reporting scope |

Continuous reporting must not be confused with a claim that every interim report satisfies all statutory year-end disclosure or audit requirements.

Accounting and Reporting retain responsibility for those distinctions.

### 38\. Custom standards infrastructure

Vimbai must support organisation-defined standards without requiring modifications to the crate.

Examples include internal financial controls, procurement standards, expenditure approval requirements, asset management policies, documentation requirements, internal reporting conventions and community financial governance standards.

Custom standards shall possess independent namespaces, version histories, issuing authority references and applicable profiles.

They must not overwrite official standards.

An internal standard must not be represented as an internationally recognised or legally mandatory standard without authoritative evidence.

### 39\. Registry architecture

The Standards registry shall support independently administered layers.

International registry

International standards and authorities

Regional registry

Regional frameworks and endorsements

National registry

National standards and adoption records

Industry registry

Specialist professional requirements

Organisation registry

Private standards and profiles

Book registry

Book-specific standards references

These layers represent scope and administration, not an automatic precedence hierarchy.

Resolution must follow explicit namespace, authority, applicability and precedence contracts.

Private definitions must remain isolated from unrelated organisations.

### 40\. Licensing and intellectual property

Standards are not universally free to reproduce or redistribute.

This is particularly important for commercial standards publications and professional accounting materials.

The crate shall support:

| Access model                   | Required behaviour                         |
| ------------------------------ | ------------------------------------------ |
| Public metadata                | Distribute where permitted                 |
| Openly licensed standard       | Import and distribute according to licence |
| Copyright-restricted standard  | Preserve permitted metadata and references |
| Organisation-licensed document | Support authorised local access            |
| Restricted translation         | Preserve applicable translation rights     |
| Unknown licence                | Do not assume redistribution permission    |

Vimbai should be able to identify and reference a standard even when its complete text cannot legally be bundled.

Licensing restrictions must not be circumvented through automated extraction or unauthorised copying.

The registry shall distinguish an authoritative source document from Vimbai's own implementation notes and independently written summaries.

### 41\. Provenance and authoritative evidence

Every authoritative standards definition shall preserve sufficient provenance.

| Provenance field          | Purpose                             |
| ------------------------- | ----------------------------------- |
| Issuing authority         | Who established the standard        |
| Publication reference     | Which official publication          |
| Edition                   | Which version                       |
| Structural locator        | Which clause or paragraph           |
| Source location           | Where the information originated    |
| Acquisition date          | When the information was obtained   |
| Verification status       | Whether the source was verified     |
| Document digest           | Integrity reference where available |
| Licensing reference       | Permitted usage                     |
| Supersession relationship | Historical continuity               |

A reference to an unofficial article must not automatically become an authoritative normative requirement.

Conflicting source claims must be preserved and resolved explicitly.

### 42\. Localisation

The Standards crate shall support multilingual metadata.

An official translated edition may possess different publication details from the original-language edition.

The registry must distinguish official translations, authorised translations, unofficial translations, independently written summaries and machine-generated translations.

Translations must not silently modify normative meaning.

Language fallback may be used for display, but normative interpretation must retain the authoritative source reference.

### 43\. Offline-first operation

| Operation                                | Internet required?                    |
| ---------------------------------------- | ------------------------------------- |
| Installed standard lookup                | No                                    |
| Historical edition lookup                | No                                    |
| Requirement reference resolution         | No                                    |
| Standards profile resolution             | No                                    |
| Local capability discovery               | No                                    |
| Installed adoption lookup                | No                                    |
| Custom standard registration             | No                                    |
| Local package import                     | No                                    |
| Installed snapshot verification          | No, with required trust material      |
| Retrieval of newly published standards   | Yes, unless imported offline          |
| Online access to restricted publications | Depends on licensing and availability |

A self-hosted Vimbai deployment must be able to maintain an independent standards registry.

An offline device must clearly distinguish its installed reference-data version from the latest available information, where known.

It must not claim current regulatory completeness when newer information has not been obtained.

### 44\. Authenticated standards updates

* Acquire an approved standards reference-data package.

* Verify source authority and licensing metadata.

* Verify package integrity and authentication.

* Validate identities, editions and requirements.

* Validate references, relationships and adoption records.

* Identify affected profiles and consuming capabilities.

* Build an immutable candidate registry snapshot.

* Activate using approved transactional storage infrastructure.

* Preserve previous snapshots and recovery evidence.

* Notify consuming components through existing event infrastructure.

A new standards package must not automatically activate unsupported accounting behaviour.

The registry may know about a new requirement before the relevant consuming component implements it.

This difference must remain visible.

### 45\. Standards change impact analysis

When a standard changes, Vimbai should be able to identify which components and profiles may be affected.

For example, a new financial reporting amendment could affect Accounting, Financial Instruments, Reporting, Compliance and existing implementation capability manifests.

The Standards crate shall provide structural impact information:

| Change                 | Potential impact                                       |
| ---------------------- | ------------------------------------------------------ |
| New requirement        | Capability coverage must be reviewed                   |
| Revised requirement    | Existing implementation evidence may need reassessment |
| Withdrawn requirement  | Historical support remains necessary                   |
| New adoption           | Applicability profiles may change                      |
| New exemption          | Affected applicability conditions may change           |
| Replaced edition       | New implementation profiles may be required            |
| Revised interpretation | Specialist domain review may be required               |

The actual implementation changes remain the responsibility of the relevant components.

### 46\. Vimbai Intelligence integration

The Standards crate shall provide deterministic reference knowledge to Vimbai Intelligence.

| Intelligence capability           | Standards contribution            |
| --------------------------------- | --------------------------------- |
| Detect outdated standards         | Edition and lifecycle metadata    |
| Identify applicable frameworks    | Applicability references          |
| Identify unsupported requirements | Capability registry               |
| Explain standards differences     | Mapping and relationship metadata |
| Detect conflicting requirements   | Conflict references               |
| Recommend implementation reviews  | Change impact information         |
| Assist historical reporting       | Historical edition resolution     |
| Assist migration                  | Standards correspondence          |
| Explain requirement sources       | Provenance                        |

Intelligence must not invent normative requirements or automatically declare legal compliance.

Recommendations shall preserve their evidence and uncertainty.

### 47\. Multimodal and OCR+ integration

Vimbai's multimodal infrastructure may extract standards references from reports, contracts, invoices, audit documents, certificates and regulatory publications.

* OCR extracts a designation or requirement reference.

* Standards resolves candidate identities and editions.

* Ambiguous or outdated references are identified.

* Provenance and authority information are returned.

* The relevant domain or authorised reviewer confirms the interpretation.

Standards shall not perform OCR, image recognition or general document processing.

It shall consume validated extracted references.

### 48\. Interoperability

The crate shall support standards-related metadata interchange.

| Format         | Purpose                                                   |
| -------------- | --------------------------------------------------------- |
| JSON           | Canonical structured metadata                             |
| CSV            | Catalogue and correspondence tables                       |
| XML            | Standards metadata exchange                               |
| NISO STS       | Standards document structure interchange where applicable |
| OSCAL          | Relevant control catalogue and profile metadata           |
| JSON-LD        | Linked metadata references                                |
| URI references | External publication and clause identification            |

The crate must not become a general document publishing platform, ontology database, security control assessment engine or XML processing framework.

Specialised interchange processing should reuse approved existing libraries and adapters.

### 49\. Search and discovery

Users should be able to discover standards without memorising their exact designations.

### Illustrative standards registry

All families

IFRS 9

Financial Instruments

Accounting

IAS 21

The Effects of Changes in Foreign Exchange Rates

Accounting

IPSAS 41

Financial Instruments

Public sector

ISO 4217

Currency codes

Currency

ISO 6166

International securities identification

Financial instruments

ISO/IEC 27001

Information security management

Security

ISO 22301

Business continuity management

Resilience

ISO 31000

Risk management guidelines

Risk

ISO 20022

Financial services messaging

Interoperability

WCAG

Web Content Accessibility Guidelines

Accessibility

Demonstration catalogue only. Inclusion does not indicate Vimbai implementation or certification.

Production search shall support designations, authorities, titles, requirement references, editions, jurisdictions, lifecycle states, applicable profiles and implementation capabilities.

### 50\. Scalability and concurrency

| Requirement                        | Proposed architecture                   |
| ---------------------------------- | --------------------------------------- |
| Large standards catalogues         | Indexed registries                      |
| Millions of requirement references | Paginated and streaming queries         |
| Deep document structures           | Iterative traversal                     |
| Concurrent readers                 | Immutable snapshots                     |
| Concurrent updates                 | Transactional activation                |
| Large historical archives          | Selective loading                       |
| Low-memory mobile devices          | Resource-aware reference-data packages  |
| Repeated resolution                | Bounded, snapshot-aware caching         |
| Multiple organisations             | Isolated namespace overlays             |
| Distributed deployments            | Existing synchronisation infrastructure |
| Failed imports                     | Staging and recovery                    |
| Long-term reproducibility          | Immutable historical revisions          |

No arbitrary hardcoded limits shall exist on the number of standards, authorities, editions, requirements, profiles, amendments, jurisdictions or languages.

Nevertheless, representation bounds, configurable resource budgets and defensive processing constraints must be enforced.

### 51\. Security requirements

| Threat                             | Required protection                             |
| ---------------------------------- | ----------------------------------------------- |
| Forged standards package           | Authenticated package verification              |
| False issuing authority            | Authority provenance verification               |
| Malicious requirement substitution | Immutable revisions and integrity references    |
| Unauthorised standards updates     | Existing authorisation infrastructure           |
| Historical tampering               | Immutable snapshot retention                    |
| False compliance claims            | Evidence-backed capability and claim validation |
| Cross-tenant contamination         | Namespace and tenancy isolation                 |
| Malicious document references      | Safe parsing and reference validation           |
| Oversized packages                 | Configurable resource budgets                   |
| Unauthorised copyrighted content   | Licensing controls                              |
| Silent standards replacement       | Explicit lifecycle relationships                |
| Failed activation                  | Transactional recovery                          |
| Rollback attacks                   | Authorised rollback and anti-rollback policy    |
| Conflicting amendments             | Explicit conflict detection                     |

All crate-owned Rust source shall enforce:

```rust
#![forbid(unsafe_code)]
```

The Standards crate must consume approved cryptographic and security infrastructure rather than create competing implementations.

### 52\. Error architecture

```text
StandardsError
├── UnknownStandard
├── UnknownAuthority
├── UnknownFamily
├── UnknownEdition
├── UnknownRevision
├── UnknownPublication
├── UnknownRequirement
├── UnknownClause
├── UnknownAmendment
├── UnknownInterpretation
├── UnknownProfile
├── UnknownAdoption
├── UnknownCapability
├── InvalidDesignation
├── InvalidAuthority
├── InvalidEdition
├── InvalidRequirement
├── InvalidDocumentStructure
├── InvalidReference
├── InvalidRelationship
├── InvalidAmendment
├── InvalidAdoption
├── InvalidProfile
├── InvalidApplicability
├── InvalidCapability
├── InvalidConformanceClaim
├── InvalidEffectivePeriod
├── DuplicateIdentity
├── NamespaceConflict
├── AmbiguousEdition
├── AmbiguousReference
├── UnresolvedReference
├── UnresolvedConflict
├── ConflictingRequirements
├── ConflictingAdoptions
├── UnsupportedRequirement
├── UnsupportedEdition
├── MissingApplicabilityContext
├── MissingVerificationEvidence
├── MissingReferenceData
├── StaleReferenceData
├── WithdrawnStandard
├── DraftStandard
├── LicensingRestriction
├── IntegrityFailure
├── SignatureVerificationFailure
├── UnsupportedSchema
├── RegistryUpdateRejected
├── ResourceBudgetExceeded
└── CompatibilityFailure
```

Errors shall be typed, machine-readable and localisable.

A missing requirement must not silently produce a successful compliance outcome.

### 53\. Integration with every Vimbai Book

| Book                       | Standards-related capabilities                            |
| -------------------------- | --------------------------------------------------------- |
| Personal                   | Applicable recordkeeping and reporting references         |
| Household                  | Applicable household financial and statistical frameworks |
| Community                  | Governance and financial reporting requirements           |
| Sole Trader                | Applicable small-business reporting standards             |
| Company                    | Financial reporting and regulatory profiles               |
| Government                 | Public-sector and statistical frameworks                  |
| Nonprofit                  | Applicable nonprofit reporting requirements               |
| Financial Institution      | Financial and prudential standards references             |
| International Organisation | Multi-jurisdiction standards profiles                     |
| Future Books               | Reusable standards infrastructure                         |

Adding a new Book must not require rewriting the Standards crate.

Basic recognition of standards references shall remain independent of subscription entitlements.

Access to licensed external standards publications remains subject to the applicable licensing arrangements.

### 54\. Migration of the existing accounting standards catalogue

The existing file:

```text
rust/crates/domains/accounting/assets/
└── accounting-standards.json
```

must not simply be copied into the new crate.

Its contents must first be separated by responsibility.

| Existing data                        | Proposed destination                              |
| ------------------------------------ | ------------------------------------------------- |
| Standard identity                    | Standards                                         |
| Standard designation                 | Standards                                         |
| Issuing authority                    | Standards                                         |
| Publication and edition metadata     | Standards                                         |
| Effective date metadata              | Standards                                         |
| Requirement references               | Standards                                         |
| Accounting principles interpretation | Accounting                                        |
| Measurement basis selection          | Accounting                                        |
| Consolidation methodology            | Accounting                                        |
| Accounting policy configuration      | Accounting                                        |
| Account mappings                     | Accounting                                        |
| Compliance assessment history        | Compliance or existing responsible domain         |
| Implementation verification evidence | Owning implementation and verification components |

The migration must preserve existing API behaviour where compatible with correctness and approved architectural decisions.

Where existing behaviour incorrectly implies compliance, the correction must be documented and tested rather than silently preserved.

### 55\. Proposed implementation sequence

| Phase | Required work                                          |
| ----- | ------------------------------------------------------ |
| M1    | Complete repository governance reconciliation          |
| M2    | Complete standards-related consumer audit              |
| M3    | Reconcile the seven existing common foundation designs |
| M4    | Establish canonical standards identity contracts       |
| M5    | Establish acyclic Cargo dependencies                   |
| M6    | Implement authority definitions                        |
| M7    | Implement standards families and definitions           |
| M8    | Implement editions and publications                    |
| M9    | Implement structural document references               |
| M10   | Implement normative requirement references             |
| M11   | Implement standards relationships                      |
| M12   | Implement amendments and interpretations               |
| M13   | Implement lifecycle infrastructure                     |
| M14   | Implement temporal resolution                          |
| M15   | Implement adoption metadata                            |
| M16   | Implement applicability contracts                      |
| M17   | Implement standards profiles                           |
| M18   | Implement conflict and precedence contracts            |
| M19   | Implement standards correspondence                     |
| M20   | Implement capability manifests                         |
| M21   | Implement conformance claim references                 |
| M22   | Implement registry snapshots                           |
| M23   | Implement national and custom standards                |
| M24   | Implement localisation                                 |
| M25   | Implement search and discovery                         |
| M26   | Implement licensing and provenance                     |
| M27   | Acquire approved authoritative metadata                |
| M28   | Implement authenticated package updates                |
| M29   | Migrate generic Accounting catalogue metadata          |
| M30   | Reconcile Accounting implementation                    |
| M31   | Reconcile Compliance and Audit                         |
| M32   | Reconcile specialist common foundations                |
| M33   | Reconcile Reporting and statistical consumers          |
| M34   | Reconcile Security and technical consumers             |
| M35   | Verify offline and distributed operation               |
| M36   | Remove superseded generic duplication                  |
| M37   | Complete independent verification                      |

Implementation shall proceed dependency-first.

Existing working accounting and ledger functionality must not be broken while introducing the Standards foundation.

### 56\. Fundamental invariants

| Invariant            | Mandatory guarantee                                          |
| -------------------- | ------------------------------------------------------------ |
| Identity             | Standards resolve unambiguously within their namespace       |
| Edition integrity    | Published edition references remain stable                   |
| Historical integrity | Previous revisions remain reproducible                       |
| Authority            | Issuing bodies remain traceable                              |
| Applicability        | Unknown applicability is not treated as applicable           |
| Adoption             | Publication is not confused with national adoption           |
| Requirements         | Missing requirements are not treated as satisfied            |
| Capability           | Unsupported behaviour cannot be represented as verified      |
| Conformance          | Claims preserve scope and evidence                           |
| Licensing            | Restricted content is not distributed without rights         |
| Determinism          | Same inputs and snapshots produce the same resolution        |
| Isolation            | Private standards cannot overwrite unrelated standards       |
| Security             | Unauthenticated packages cannot become trusted automatically |
| Resilience           | Failed updates preserve the previous valid registry          |
| Non-duplication      | Specialist algorithms remain with their owning crates        |

### 57\. Testing and verification

| Verification suite | Required coverage                                 |
| ------------------ | ------------------------------------------------- |
| Identity           | Namespace collisions and stable references        |
| Authorities        | Authority changes and historical identities       |
| Editions           | Version resolution and immutable revisions        |
| Publications       | Source and document references                    |
| Requirements       | Normative levels and structural references        |
| Relationships      | Supersession and dependency semantics             |
| Amendments         | Ordering, conflicts and effective dates           |
| Lifecycle          | Draft, effective, withdrawn and replaced states   |
| Applicability      | Conditional, unknown and excluded outcomes        |
| Adoption           | Identical, partial and modified adoption          |
| Profiles           | Composition and inheritance                       |
| Precedence         | Explicit overrides and unresolved conflicts       |
| Mappings           | Exact and partial correspondence                  |
| Capabilities       | Unsupported and verified requirement distinctions |
| Conformance        | Invalid and unsupported claims                    |
| Historical         | Effective-time and knowledge-time reproduction    |
| Licensing          | Restricted and permitted distribution             |
| Registry           | Immutable snapshot consistency                    |
| Integrity          | Forged and corrupted packages                     |
| Recovery           | Failed activation and authorised rollback         |
| Compatibility      | Legacy catalogue migration                        |
| Concurrency        | Consistent concurrent readers                     |
| Property           | Structural and temporal invariants                |
| Fuzz               | Malformed standards packages                      |
| Offline            | Operation without network access                  |
| Scale              | Large catalogues and requirement graphs           |
| Integration        | Existing Vimbai consumers                         |

### 58\. Acceptance targets

| Metric                                               | Target |
| ---------------------------------------------------- | ------ |
| Approved baseline standards metadata coverage        | 100%   |
| Approved historical edition coverage                 | 100%   |
| Provenance for authoritative definitions             | 100%   |
| Preservation of canonical identifiers                | 100%   |
| Verification evidence for verified capability claims | 100%   |
| Duplicate canonical identities                       | 0      |
| Fabricated authoritative requirements                | 0      |
| Silent standards replacement                         | 0      |
| False automatic compliance claims                    | 0      |
| Unauthorised copyrighted content distribution        | 0      |
| Unauthorised namespace overwrites                    | 0      |
| Duplicate accounting engines                         | 0      |
| Duplicate Ledger Core implementations                | 0      |
| Duplicate security enforcement engines               | 0      |
| Unsafe crate-owned Rust                              | 0      |
| Arbitrary hardcoded standards-count limits           | 0      |

These are future acceptance criteria, not measured results.

Coverage must be measured against explicitly approved, authoritative and legally usable datasets.

Absolute completeness across every unpublished, proprietary or undocumented standard cannot be guaranteed.

### 59\. Individual file design requirements

Every implementation file shall possess an individual design contract consistent with the repository's governing requirements.

| Section             | Required information                       |
| ------------------- | ------------------------------------------ |
| PURPOSE             | Reason for existence                       |
| STATUS              | Current readiness and implementation state |
| SCOPE               | Responsibilities owned                     |
| NON_SCOPE           | Responsibilities explicitly excluded       |
| PUBLIC_CONTRACTS    | Public types and interfaces                |
| DEPENDENCIES        | Approved dependencies                      |
| INVARIANTS          | Mandatory correctness properties           |
| DATA_MODEL          | Canonical representation                   |
| ALGORITHMS          | Computational behaviour                    |
| NORMATIVE_SEMANTICS | Requirement interpretation boundaries      |
| TEMPORAL_SEMANTICS  | Edition and applicability resolution       |
| ERROR_SEMANTICS     | Failure behaviour                          |
| SECURITY            | Trust boundaries                           |
| CONCURRENCY         | Concurrent operation                       |
| RESOURCE_MANAGEMENT | Resource constraints                       |
| PROVENANCE          | Authoritative source requirements          |
| LICENSING           | Permitted content usage                    |
| INTEROPERABILITY    | External representations                   |
| COMPATIBILITY       | Existing consumer obligations              |
| VERIFICATION        | Required test evidence                     |
| ACCEPTANCE_CRITERIA | Completion conditions                      |
| FREEZE_CRITERIA     | Conditions for stable contracts            |

Empty modules, invented standards metadata, fabricated requirements, placeholder algorithms and unsupported capability declarations shall not satisfy implementation acceptance.

### 60\. D4 design readiness checklist

### Standards design acceptance

0/36

### 0%

Complete repository governance reconciliation

Complete standards consumer audit

Canonical standards identities

Authority and publication contracts

Edition and revision architecture

Normative requirement contracts

Structural clause references

Amendment and interpretation contracts

Lifecycle architecture

Temporal applicability

National adoption architecture

Standards profiles

Precedence and conflict resolution

Standards correspondence

Capability manifest architecture

Conformance claim contracts

Historical reproducibility

Custom standards infrastructure

Worldwide coverage plan

Multilingual metadata

Licensing verification

Authoritative data provenance

Immutable registry snapshots

Authenticated updates and recovery

Offline-first operation

Accounting integration

Ledger Core non-duplication

Classification integration

Other common foundation reconciliation

Compliance and Audit integration

Security integration

Legacy catalogue migration

Acyclic dependency verification

Individual file specifications

Complete verification specifications

Independent D4 assessment

Future design acceptance checklist. Selecting items does not constitute independent verification.

### 61\. Expanded common foundation architecture

The Standards crate becomes the eighth specialist common foundation discussed.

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
│   └── tests/
│
├── standards/
│   ├── Cargo.toml
│   ├── STANDARDS-DESIGN.md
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

This represents the proposed expanded architecture, not the current implemented repository structure.

### 62\. Progress across the 15 common foundations

Foundation design coverage, including this document

### 8 of 15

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

In repository

Standards

Design drafted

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

Design-document coverage: 53.3%. This does not represent implementation or production readiness.

### 63\. Overall institutional architecture

Standards

Which authoritative requirements and editions apply?

Classification

How is the economic concept categorised?

Jurisdiction

Which legal or territorial context applies?

Calendar

When does the event or requirement apply?

Currency

Which monetary denomination is involved?

Units

Which quantity or measurement is involved?

Commodities

Which physical resource is involved?

Financial Instruments

Which contractual financial rights or obligations exist?

Financial calculations

How are the required amounts calculated?

Accounting

How is the event financially recognised?

Ledger Core

How are authoritative recording invariants preserved?

Compliance and Audit

What evidence supports compliance and assurance?

Each component answers a different question.

No component should absorb another component's responsibilities merely because their subject matter overlaps.

### 64\. Repository verification and outstanding work

| Verification item                            | Status              |
| -------------------------------------------- | ------------------- |
| Actual repository accessed                   | Verified            |
| Repository commit identified                 | Verified            |
| Common directory inspected                   | Verified            |
| Standards directory existence                | Not present         |
| Seven preceding design documents             | Present             |
| Workspace Cargo.toml                         | Fully inspected     |
| Common public interface                      | Fully inspected     |
| Accounting standards implementation          | Partially inspected |
| Accounting standards JSON catalogue          | Partially inspected |
| ISO currency implementation                  | Partially inspected |
| Ledger Core public interface                 | Fully inspected     |
| Classification design document               | Partially inspected |
| Repository AGENTS.md                         | Partially inspected |
| Complete repository-wide consumer audit      | Outstanding         |
| Open PR and branch reconciliation            | Outstanding         |
| Roadmap and ADR reconciliation               | Outstanding         |
| Authoritative standards metadata acquisition | Outstanding         |
| Licensing verification                       | Outstanding         |
| Complete dependency reconciliation           | Outstanding         |
| Individual file design contracts             | Outstanding         |
| D4 certification                             | Not achieved        |
| Repository modifications                     | None                |

The proposed package name, directory hierarchy, capability registry, standards profiles, adoption model and migration sequence are architectural decisions introduced in this design.

The entire repository, all governance documents and every standards-related consumer were not fully inspected. Consequently, this is a comprehensive proposed architecture grounded in actual repository evidence, not yet a frozen implementation specification.

### 65\. Ultimate objective

The `vimbai_standards` crate shall become Vimbai's universal standards reference infrastructure, capable of accommodating reliably documented international, national, regional, professional, industrial, technical and independently established standards across present and future operating environments.

It shall allow Vimbai to evolve alongside changing accounting frameworks, regulations, financial systems, technologies and institutional requirements without fundamental architectural redesign.

Most importantly, it shall establish a permanent distinction between:

* Knowing that a standard exists.

* Knowing which edition applies.

* Understanding its authoritative requirements.

* Implementing those requirements.

* Verifying their implementation.

* Establishing actual organisational compliance.

Standards shall own standards reference infrastructure. Specialist components shall implement their respective requirements. Accounting shall own financial recognition and measurement. Ledger Core shall preserve authoritative financial recording invariants. Compliance and Audit shall assess the supporting evidence.

This separation is essential if Vimbai is to become dependable global financial infrastructure rather than merely a financial application containing a catalogue of standards.


## Candidate 120: source-bound reconciliation (NotRun)

Pinned evidence: [rust/crates/common/standards/STANDARDS-DESIGN.md](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/common/standards/STANDARDS-DESIGN.md#L7). The pinned Common owner narrative preserves the quoted ownership boundary. Archived file-level coverage counts are planned scope, not a declaration that each target is reconciled or runtime-tested; held paths stay open.

Reconciliation rule: Publication, adoption, and effective edition labels remain separate; owner-local reference metadata cannot decide compliance. See [S02](STANDARDS-ACCEPTANCE-172.md#s02) (proposed NotRun).

File-specific proposed acceptance (NotRun): S02: synthetic edition published June, adopted July and applicable August; July lookup preserves the preceding edition for applicable-reference view.

Archived requirements retained below as proposed design, not runtime or coverage evidence.

### Rev172: Standards file-level implementation readiness

The pinned map contains 507 Rust paths. This overlay adds 507 scoped colocated contracts and preserves original source and design content. [Acceptance and compatibility](STANDARDS-ACCEPTANCE-172.md) documents the qualified boundary; new acceptance is NotRun. All identified mapped paths are now covered. This area remains design-only. No source or workflow changed.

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
| FC-223 | `adoption/jurisdiction.rs` | `adoption/adoption_record.rs`, `adoption/adoption_scope.rs`, `adoption/adoption_authority.rs` |
| FC-226 | `editions/validity.rs` | `editions/edition_resolution.rs`, `historical/effective_period.rs` |
| FC-227 | `identity/issuers.rs` | `authorities/issuing_body.rs`, `identity/authority_id.rs` |
| FC-230 | `policy/evidence.rs` | `capabilities/requirement_support.rs`, `capabilities/verification_evidence.rs`, `capabilities/supported_scope.rs` |
| FC-233 | `provisions/references.rs` | `references/clause_reference.rs`, `references/reference_resolution.rs`, `structure/structural_locator.rs` |
| FC-235 | `registry/validation.rs` | `validation/registry.rs`, `validation/references.rs`, `validation/validation_report.rs` |
| FC-237 | `relationships/supersession.rs` | `relationships/supersedes.rs`, `relationships/replaces.rs`, `lifecycle/replacement.rs` |

### Decisions

| Question | Decision |
| --- | --- |
| Compliance results | FC-230 is evidence of what Vimbai supports, so it goes to `capabilities/`. Whether a set of books complies is decided by Compliance and Accounting |
| Published, adopted and applicable | Three separate facts. None implies the next |
| Requirement with no test evidence | "Unverified", never "pass" |

### One definition each

These pairs share a name and would define the same thing twice. The file on the left defines it. The one on the right uses it and adds only
what its own folder needs.

| Defines | Uses |
| --- | --- |
| `definitions/document_reference.rs` | `interoperability/document_reference.rs` |
| `authorities/jurisdiction_reference.rs` | `national/jurisdiction_reference.rs` |

### Still open

- Standards texts are copyright. Only references may be stored until permission is given.
- Which standards, editions and adoptions Vimbai ships, and from which source. The register holds the IFRS for SMEs Accounting Standard and
  its three editions by reference. The older catalogue of fourteen standards behind `/standards` (`rust/crates/domains/accounting/assets/
  accounting-standards.json`) has dates nobody has checked against the issuers, and moves into this register once they are checked.

### As built, 2026-12-29

The crate `vimbai_standards` exists with `identity`, `authorities`, `definitions`, `editions`, `adoption`, `licensing`, `capabilities` and
`registry`. Every page of the crate says what was built and where it is tested, where its subject lives, or why it was not built.

| Case | Test |
| --- | --- |
| S01, two publishers with one title | `two_publishers_with_one_title_are_not_answered_by_the_first` in `src/registry/tests.rs` |
| S02, published in June, adopted in July, applying in August | `an_edition_published_in_june_adopted_in_july_and_applying_in_august_is_not_used_in_july` in `src/registry/tests.rs` |
| S03, eight of ten requirements | `eight_of_ten_requirements_is_not_complete_and_the_two_open_are_named` in `src/capabilities/coverage_report.rs` |
| S04, restricted redistribution | `a_restricted_standard_gives_a_citation_and_never_its_text` in `src/registry/tests.rs` |

- The first user is the accounting standard and edition named on a report. A Book states the standard it reports under from a day
  (`/accounting/reporting-standard`, the page "The standard you report under"), or its own basis in its own words. The balance sheet and the
  income statement carry `prepared_under`: the edition that applies to the financial year of the report's last day, any later edition already
  issued, and whether a later edition is applied early. A Book that said nothing names no standard.
- Not built: requirements, conformance, amendments, interpretations and mappings between standards wait for a standard whose requirements
  may be held. No adoption is bundled until its source is chosen.
