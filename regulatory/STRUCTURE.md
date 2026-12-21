Worked for 22s

### VIMBAI — Global Corporate Regulatory Governance and Authorization Infrastructure

### REGULATORY-DESIGN.md

The `Vimbai/regulatory/` architecture shall establish Vimbai's authoritative corporate regulatory governance, licensing, registration, certification, market access, regulatory assurance and lawful operational authorization framework.

It shall support Vimbai's expansion across national, subnational, regional, supranational and international jurisdictions without requiring fundamental changes to its financial, accounting, security or operational engines.

The design shall consolidate all the regulatory directories, subdirectories, nested directories, requirements and architectural guarantees discussed throughout this conversation.

A fundamental distinction shall remain mandatory: Vimbai's own corporate regulatory obligations are separate from the regulatory obligations of its customers.

The regulatory directory shall not duplicate Ledger Core, Accounting, Compliance, Jurisdiction, Security, Monetization, Capabilities, Runtime or any other authoritative component.

### 1\. Repository verification

I have accessed the actual Vimbai repository through the GitHub connector and pinned this inspection to the following commit:

```text
a8b5ac33941a5a008718c45c6771f0d78de503d3
```

[View the inspected repository commit](https://github.com/Benwellonedge28/Vimbai/tree/a8b5ac33941a5a008718c45c6771f0d78de503d3?utm_source=chatgpt.com)

| Property                     | Specification                                                     |
| ---------------------------- | ----------------------------------------------------------------- |
| Repository                   | Benwellonedge28/Vimbai                                            |
| Proposed directory           | Vimbai/regulatory/                                                |
| Architecture layer           | Corporate regulatory governance                                   |
| Design document              | REGULATORY-DESIGN.md                                              |
| Architecture contract        | REGULATORY-CONTRACT.md                                            |
| Target engineering readiness | D4                                                                |
| Target regulatory readiness  | R5, proposed internal classification                              |
| Geographic coverage          | Global and extensible                                             |
| Configuration                | Declarative, versioned and machine-readable                       |
| Deployment coverage          | Offline, cloud, self-hosted, distributed, federated and sovereign |
| Financial operating model    | Non-custodial                                                     |
| Design status                | Proposed new directory                                            |

### 1.1 Verified existing repository structure

```text
Vimbai/
├── apps/
├── catalog/
│   ├── CATALOG-DESIGN.md
│   ├── README.md
│   ├── deregistered-duplicates.json
│   ├── ownership.json
│   └── services/
├── contracts/
├── docs/
├── gateway/
├── infrastructure/
├── legal-and-policies/
│   ├── Data_Processing_Agreement.md
│   ├── End_User_License_Agreement.md
│   ├── LEGAL-AND-POLICIES-DESIGN.md
│   ├── Privacy_Policy.md
│   ├── Security_Whitepaper.md
│   ├── Service_Level_Agreement.md
│   └── Terms_of_Service.md
├── rust/
│   └── crates/
│       ├── adapters/
│       ├── application/
│       ├── calculations/
│       ├── common/
│       ├── domains/
│       ├── kernel/
│       ├── platform/
│       └── runtime/
└── scripts/
```

There is no existing `regulatory/` directory in the inspected commit. Consequently, this design introduces a new top-level directory rather than replacing an existing implementation.

### 1.2 Verified related components

The repository already contains the following relevant directories:

```text
rust/crates/
├── common/
│   ├── calendar/
│   ├── classification/
│   ├── contracts/
│   ├── internationalisation/
│   ├── jurisdiction/
│   └── standards/
├── domains/
│   ├── accounting/
│   ├── analytics/
│   ├── audit/
│   ├── automation/
│   ├── compliance/
│   │   ├── COMPLIANCE-DESIGN.md
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── privacy.rs
│   │       ├── regulation.rs
│   │       ├── risks.rs
│   │       └── sox.rs
│   ├── contracts/
│   ├── risk/
│   ├── security/
│   ├── taxation/
│   └── workflow/
├── kernel/
│   ├── ledger-core/
│   └── ledger-services/
├── platform/
│   ├── access-control/
│   ├── admin/
│   ├── books/
│   ├── capabilities/
│   ├── documents/
│   ├── events/
│   ├── identity/
│   ├── integrations/
│   ├── intelligence/
│   ├── monetization/
│   ├── notifications/
│   ├── offline-sync/
│   ├── reference-data/
│   └── tenancy/
└── runtime/
```

Some of these directories contain proposed design documents rather than completed executable crates. Their existence must not be interpreted as evidence of production readiness.

### 1.3 Repository findings requiring reconciliation

| ID       | Verified finding                                                         | Required architectural response                                    |
| -------- | ------------------------------------------------------------------------ | ------------------------------------------------------------------ |
| REG-F001 | No root regulatory/ directory exists                                     | Introduce the proposed directory                                   |
| REG-F002 | Compliance already implements company-specific regulation records        | Reuse Compliance for operational obligation management             |
| REG-F003 | Compliance currently recognizes four regulation status values            | Expand the existing Compliance contract where necessary            |
| REG-F004 | Compliance reports 100% compliance when no regulations are recorded      | Distinguish unassessed from compliant                              |
| REG-F005 | Compliance ignores invalid status changes while updating the review date | Require explicit validation and preserve review evidence           |
| REG-F006 | Jurisdiction already has a specialist design                             | Reference canonical jurisdiction and authority identifiers         |
| REG-F007 | Capabilities already has a specialist design                             | Delegate runtime feature enforcement                               |
| REG-F008 | Monetization already has a specialist design                             | Keep commercial entitlement separate from regulatory authorization |
| REG-F009 | legal-and-policies/ already owns legal agreements                        | Reference agreements instead of duplicating them                   |
| REG-F010 | catalog/ already contains ownership and service definitions              | Reference authoritative product and service identities             |
| REG-F011 | Several relevant components are currently design-stage directories       | Establish implementation dependencies and readiness gates          |

Relevant inspected sources:

* [Existing regulation.rs](https://github.com/Benwellonedge28/Vimbai/blob/a8b5ac33941a5a008718c45c6771f0d78de503d3/rust/crates/domains/compliance/src/regulation.rs?utm_source=chatgpt.com)

* [COMPLIANCE-DESIGN.md](https://github.com/Benwellonedge28/Vimbai/blob/a8b5ac33941a5a008718c45c6771f0d78de503d3/rust/crates/domains/compliance/COMPLIANCE-DESIGN.md?utm_source=chatgpt.com)

* [JURISDICTION-DESIGN.md](https://github.com/Benwellonedge28/Vimbai/blob/a8b5ac33941a5a008718c45c6771f0d78de503d3/rust/crates/common/jurisdiction/JURISDICTION-DESIGN.md?utm_source=chatgpt.com)

* [CAPABILITIES-DESIGN.md](https://github.com/Benwellonedge28/Vimbai/blob/a8b5ac33941a5a008718c45c6771f0d78de503d3/rust/crates/platform/capabilities/CAPABILITIES-DESIGN.md?utm_source=chatgpt.com)

* [MONETIZATION-DESIGN.md](https://github.com/Benwellonedge28/Vimbai/blob/a8b5ac33941a5a008718c45c6771f0d78de503d3/rust/crates/platform/monetization/MONETIZATION-DESIGN.md?utm_source=chatgpt.com)

* [LEGAL-AND-POLICIES-DESIGN.md](https://github.com/Benwellonedge28/Vimbai/blob/a8b5ac33941a5a008718c45c6771f0d78de503d3/legal-and-policies/LEGAL-AND-POLICIES-DESIGN.md?utm_source=chatgpt.com)

### PART II — ARCHITECTURAL PURPOSE

### 2\. Fundamental responsibilities

The regulatory architecture shall establish the requirements governing:

* Vimbai's incorporation, corporate existence and international operations.

* Licences, registrations, certifications, permits and exemptions.

* International market entry, continuing operation and withdrawal.

* Product, service and feature-level regulatory authorization.

* Corporate taxation and digital services obligations.

* Software distribution and software-specific regulation.

* Privacy, cybersecurity, data residency and sovereignty.

* Regulatory thresholds and business growth.

* Regulatory intelligence, interpretation and legislative changes.

* Regulatory conflicts, enforcement, investigations and disputes.

* Customer protection, digital rights and lawful access.

* Independent regulatory assurance and transparency.

* Regulatory continuity, preservation and institutional succession.

### 3\. Architectural placement

```text
Vimbai/
├── apps/
├── catalog/
├── contracts/
├── docs/
├── gateway/
├── infrastructure/
├── legal-and-policies/
├── regulatory/                 # NEW
├── rust/
└── scripts/
```

Although referred to as the regulatory crate throughout the discussion, `Vimbai/regulatory/` shall initially be a non-executable governance and configuration component, not a standalone Rust crate.

It shall contain declarative requirements, schemas, regulatory determinations, approved authorization manifests, evidence references, documentation and conformance fixtures.

Executable processing shall remain within the responsible Rust crates.

### PART III — COMPREHENSIVE DIRECTORY ARCHITECTURE

### 4\. Master documentation hierarchy

```text
regulatory/
├── README.md
├── REGULATORY-DESIGN.md
├── REGULATORY-CONTRACT.md
├── REGULATORY-BOUNDARIES.md
├── REGULATORY-GOVERNANCE.md
├── REGULATORY-PERIMETER.md
├── REGULATORY-JURISDICTIONS.md
├── REGULATORY-LICENSING.md
├── REGULATORY-MARKET-ACCESS.md
├── REGULATORY-AUTHORISATION.md
├── REGULATORY-SOFTWARE.md
├── REGULATORY-TAXATION.md
├── REGULATORY-PRIVACY.md
├── REGULATORY-SOVEREIGNTY.md
├── REGULATORY-SECURITY.md
├── REGULATORY-OFFLINE.md
├── REGULATORY-CONFLICTS.md
├── REGULATORY-INTELLIGENCE.md
├── REGULATORY-SIMULATION.md
├── REGULATORY-ASSURANCE.md
├── REGULATORY-TRANSPARENCY.md
├── REGULATORY-ENFORCEMENT.md
├── REGULATORY-CONTINUITY.md
├── REGULATORY-PRESERVATION.md
├── REGULATORY-INTEGRATION.md
├── REGULATORY-VERIFICATION.md
├── REGULATORY-IMPLEMENTATION.md
├── REGULATORY-ROADMAP.md
├── REGULATORY-ONTOLOGY.md
├── REGULATORY-TRACEABILITY.md
├── REGULATORY-COMPLETENESS.md
├── REGULATORY-DATA-CONTRACT.md
├── REGULATORY-THREAT-MODEL.md
├── REGULATORY-RELEASE-CONTRACT.md
├── CHANGELOG.md
├── OWNERSHIP.yaml
├── MANIFEST.yaml
└── VERSION
```

All directory trees in the following sections are continuations of the same root `regulatory/` directory.

Where earlier discussions proposed overlapping directories, they shall be retained as distinct concern-specific views or reference indexes, not independent sources of the same regulatory facts.

### 5\. Governance and corporate legal entities

```text
regulatory/
├── governance/
│   ├── policies/
│   ├── responsibilities/
│   ├── accountability/
│   ├── regulatory_strategy/
│   ├── risk_appetite/
│   ├── delegated_authority/
│   ├── segregation_of_duties/
│   ├── approvals/
│   ├── oversight/
│   ├── escalation/
│   ├── committees/
│   ├── officer_requirements/
│   └── governance_reviews/
│
├── legal_entities/
│   ├── holding_companies/
│   ├── operating_companies/
│   ├── subsidiaries/
│   ├── branches/
│   ├── establishments/
│   ├── beneficial_ownership/
│   ├── local_representatives/
│   ├── authorised_officers/
│   ├── entity_authorisations/
│   ├── entity_relationships/
│   └── entity_history/
│
├── corporate_operations/
│   ├── incorporation/
│   ├── corporate_governance/
│   ├── foreign_company_registration/
│   ├── annual_returns/
│   ├── statutory_registers/
│   ├── beneficial_ownership/
│   ├── director_requirements/
│   ├── statutory_audits/
│   ├── employment/
│   │   ├── labour_laws/
│   │   ├── minimum_wages/
│   │   ├── working_hours/
│   │   ├── social_security/
│   │   ├── remote_employment/
│   │   └── international_employment/
│   ├── immigration/
│   ├── occupational_safety/
│   ├── mandatory_insurance/
│   ├── anti_corruption/
│   ├── anti_bribery/
│   ├── whistleblower_protection/
│   ├── corporate_ethics/
│   ├── environmental_obligations/
│   └── corporate_succession/
│
├── international_presence/
│   ├── foreign_establishments/
│   ├── permanent_establishments/
│   ├── representative_offices/
│   ├── subsidiaries/
│   ├── branches/
│   ├── local_agents/
│   ├── registered_addresses/
│   ├── local_directors/
│   ├── local_ownership/
│   ├── local_capital_requirements/
│   ├── foreign_investment_restrictions/
│   ├── economic_substance/
│   ├── beneficial_ownership_disclosures/
│   ├── profit_repatriation/
│   ├── foreign_exchange_controls/
│   └── cross_border_contracting/
│
├── regulatory_accountability/
│   ├── responsible_entity_references/
│   ├── responsible_officer_references/
│   ├── delegated_responsibilities/
│   ├── accountability_matrices/
│   └── succession_requirements/
│
└── regulatory_independence/
    ├── independent_review/
    ├── conflicts_of_interest/
    ├── reviewer_eligibility/
    ├── oversight_requirements/
    └── independence_evidence/
```

Legal entities shall reference authoritative identity, ownership and organizational records. This directory shall own their regulatory relationships, not their general identity records.

### 6\. Legal frameworks and regulatory ontology

```text
regulatory/
├── legal_frameworks/
│   ├── constitutions/
│   ├── legislation/
│   │   ├── primary/
│   │   ├── secondary/
│   │   └── delegated/
│   ├── regulations/
│   ├── directives/
│   ├── treaties/
│   ├── regulatory_guidance/
│   ├── court_decisions/
│   ├── administrative_decisions/
│   ├── amendments/
│   ├── repeals/
│   ├── transitional_provisions/
│   └── source_references/
│
├── ontology/
│   ├── REGULATORY-ONTOLOGY.md
│   ├── concepts/
│   │   ├── obligations/
│   │   ├── permissions/
│   │   ├── prohibitions/
│   │   ├── restrictions/
│   │   ├── exemptions/
│   │   └── authorisations/
│   ├── classifications/
│   │   ├── regulated_activities/
│   │   ├── regulated_entities/
│   │   ├── regulated_products/
│   │   └── regulatory_instruments/
│   ├── relationships/
│   │   ├── applies_to/
│   │   ├── supersedes/
│   │   ├── exempts/
│   │   ├── requires/
│   │   ├── prohibits/
│   │   └── depends_on/
│   ├── terminology/
│   ├── semantic_mappings/
│   └── validation/
│
├── regulatory_interpretation/
│   ├── applicability/
│   ├── legal_opinions/
│   ├── interpretations/
│   ├── conflicts_of_law/
│   ├── precedence/
│   ├── uncertainties/
│   ├── exceptions/
│   └── determinations/
│
├── regulatory_precedents/
│   ├── judicial_precedents/
│   ├── administrative_precedents/
│   ├── historical_determinations/
│   └── applicability_references/
│
├── regulatory_uncertainty/
│   ├── unresolved_questions/
│   ├── ambiguous_requirements/
│   ├── competing_interpretations/
│   └── resolution_requirements/
│
└── regulatory_proportionality/
    ├── entity_scale/
    ├── activity_scale/
    ├── risk_based_requirements/
    └── proportionality_determinations/
```

The ontology shall reference `common/classification/`, `common/jurisdiction/` and `common/standards/`. It shall define regulatory-specific relationships without introducing competing universal classifications.

### 7\. International and regional regulation

```text
regulatory/
├── international/
│   ├── trade/
│   ├── taxation/
│   ├── sanctions/
│   ├── export_controls/
│   ├── import_controls/
│   ├── intellectual_property/
│   ├── data_protection/
│   ├── cybersecurity/
│   ├── international_cooperation/
│   ├── human_rights/
│   ├── international_treaties/
│   └── international_standards/
│
├── regional/
│   ├── african_union/
│   ├── sadc/
│   ├── comesa/
│   ├── ecowas/
│   ├── eac/
│   ├── afcfta/
│   ├── european_union/
│   ├── eea/
│   ├── asean/
│   ├── gcc/
│   ├── mercosur/
│   ├── caricom/
│   ├── usmca/
│   └── other_regional_frameworks/
│
└── regulatory_interoperability/
    ├── mutual_recognition/
    ├── equivalence/
    ├── passporting/
    ├── licence_recognition/
    ├── certification_recognition/
    ├── cross_border_cooperation/
    ├── exchange_formats/
    └── authority_exchange_requirements/
```

Regional membership shall be resolved from the Jurisdiction foundation. It must not be inferred solely from a directory name.

### 8\. Worldwide jurisdiction coverage

The following is the initial conventional 195-country coverage target, including the two UN observer states. It is a directory inventory, not a declaration that Vimbai is authorized to operate in these markets.

```text
regulatory/jurisdictions/
├── africa/
│   ├── DZ/
│   ├── AO/
│   ├── BJ/
│   ├── BW/
│   ├── BF/
│   ├── BI/
│   ├── CV/
│   ├── CM/
│   ├── CF/
│   ├── TD/
│   ├── KM/
│   ├── CG/
│   ├── CD/
│   ├── CI/
│   ├── DJ/
│   ├── EG/
│   ├── GQ/
│   ├── ER/
│   ├── SZ/
│   ├── ET/
│   ├── GA/
│   ├── GM/
│   ├── GH/
│   ├── GN/
│   ├── GW/
│   ├── KE/
│   ├── LS/
│   ├── LR/
│   ├── LY/
│   ├── MG/
│   ├── MW/
│   ├── ML/
│   ├── MR/
│   ├── MU/
│   ├── MA/
│   ├── MZ/
│   ├── NA/
│   ├── NE/
│   ├── NG/
│   ├── RW/
│   ├── ST/
│   ├── SN/
│   ├── SC/
│   ├── SL/
│   ├── SO/
│   ├── ZA/
│   ├── SS/
│   ├── SD/
│   ├── TZ/
│   ├── TG/
│   ├── TN/
│   ├── UG/
│   ├── ZM/
│   └── ZW/
│
├── asia/
│   ├── AF/
│   ├── AM/
│   ├── AZ/
│   ├── BH/
│   ├── BD/
│   ├── BT/
│   ├── BN/
│   ├── KH/
│   ├── CN/
│   ├── CY/
│   ├── GE/
│   ├── IN/
│   ├── ID/
│   ├── IR/
│   ├── IQ/
│   ├── IL/
│   ├── JP/
│   ├── JO/
│   ├── KZ/
│   ├── KW/
│   ├── KG/
│   ├── LA/
│   ├── LB/
│   ├── MY/
│   ├── MV/
│   ├── MN/
│   ├── MM/
│   ├── NP/
│   ├── KP/
│   ├── OM/
│   ├── PK/
│   ├── PS/
│   ├── PH/
│   ├── QA/
│   ├── SA/
│   ├── SG/
│   ├── KR/
│   ├── LK/
│   ├── SY/
│   ├── TJ/
│   ├── TH/
│   ├── TL/
│   ├── TR/
│   ├── TM/
│   ├── AE/
│   ├── UZ/
│   ├── VN/
│   └── YE/
│
├── europe/
│   ├── AL/
│   ├── AD/
│   ├── AT/
│   ├── BY/
│   ├── BE/
│   ├── BA/
│   ├── BG/
│   ├── HR/
│   ├── CZ/
│   ├── DK/
│   ├── EE/
│   ├── FI/
│   ├── FR/
│   ├── DE/
│   ├── GR/
│   ├── HU/
│   ├── IS/
│   ├── IE/
│   ├── IT/
│   ├── LV/
│   ├── LI/
│   ├── LT/
│   ├── LU/
│   ├── MT/
│   ├── MD/
│   ├── MC/
│   ├── ME/
│   ├── NL/
│   ├── MK/
│   ├── NO/
│   ├── PL/
│   ├── PT/
│   ├── RO/
│   ├── RU/
│   ├── SM/
│   ├── RS/
│   ├── SK/
│   ├── SI/
│   ├── ES/
│   ├── SE/
│   ├── CH/
│   ├── UA/
│   ├── GB/
│   └── VA/
│
├── north_america/
│   ├── AG/
│   ├── BS/
│   ├── BB/
│   ├── BZ/
│   ├── CA/
│   ├── CR/
│   ├── CU/
│   ├── DM/
│   ├── DO/
│   ├── SV/
│   ├── GD/
│   ├── GT/
│   ├── HT/
│   ├── HN/
│   ├── JM/
│   ├── MX/
│   ├── NI/
│   ├── PA/
│   ├── KN/
│   ├── LC/
│   ├── VC/
│   ├── TT/
│   └── US/
│
├── south_america/
│   ├── AR/
│   ├── BO/
│   ├── BR/
│   ├── CL/
│   ├── CO/
│   ├── EC/
│   ├── GY/
│   ├── PY/
│   ├── PE/
│   ├── SR/
│   ├── UY/
│   └── VE/
│
├── oceania/
│   ├── AU/
│   ├── FJ/
│   ├── KI/
│   ├── MH/
│   ├── FM/
│   ├── NR/
│   ├── NZ/
│   ├── PW/
│   ├── PG/
│   ├── WS/
│   ├── SB/
│   ├── TO/
│   ├── TV/
│   └── VU/
│
├── territories/
│   ├── dependencies/
│   ├── overseas_territories/
│   ├── autonomous_territories/
│   ├── crown_dependencies/
│   ├── special_administrative_regions/
│   └── other_territories/
│
├── other_territories/
│   └── jurisdiction_references/
│
├── special_economic_zones/
├── supranational/
├── disputed_jurisdictions/
├── historical_jurisdictions/
├── extraterritorial/
└── international_waters/
```

Coverage shall not be permanently limited to these 195 country entries. The Jurisdiction foundation shall determine canonical identifiers, historical relationships and politically neutral representations.

### 9\. Standard country regulatory package

Every country shall support the same extensible package structure.

Zimbabwe shall be the initial implementation and validation jurisdiction.

```text
regulatory/jurisdictions/africa/ZW/
├── README.md
├── ZW-REGULATORY-ASSESSMENT.md
├── jurisdiction.yaml
├── legal_sources.yaml
├── regulatory_authorities.yaml
├── market_access.yaml
├── corporate_requirements.yaml
├── licences.yaml
├── registrations.yaml
├── certifications.yaml
├── exemptions.yaml
├── taxation.yaml
├── data_protection.yaml
├── data_residency.yaml
├── cybersecurity.yaml
├── consumer_protection.yaml
├── electronic_invoicing.yaml
├── fiscalisation.yaml
├── financial_services.yaml
├── intellectual_property.yaml
├── feature_permissions.yaml
├── reporting_obligations.yaml
├── renewal_requirements.yaml
├── restrictions.yaml
├── evidence_manifest.yaml
├── changelog.yaml
│
├── national/
│   ├── requirements/
│   ├── determinations/
│   └── authorisations/
├── subnational/
│   ├── provinces/
│   ├── districts/
│   ├── municipalities/
│   └── local_authorities/
├── legal_entities/
├── corporate_operations/
├── market_access/
├── licences/
├── registrations/
├── certifications/
├── taxation/
├── privacy/
├── cybersecurity/
├── software/
├── consumer_protection/
├── employment/
├── distribution/
├── public_sector/
├── sectoral/
├── regulatory_thresholds/
├── regulatory_conflicts/
├── regulatory_updates/
├── regulatory_reporting/
├── regulatory_assurance/
├── regulatory_continuity/
├── regulatory_exit/
├── evidence_references/
├── authorisation_manifests/
├── historical_versions/
└── verification/
```

Country packages shall contain jurisdiction-specific records and references. Universal schemas and common definitions shall remain centralized.

### 10\. Regulatory authorities and relationships

```text
regulatory/
├── regulatory_authorities/
│   ├── registry/
│   ├── references/
│   ├── mandates/
│   ├── authority_relationships/
│   ├── contacts/
│   ├── correspondence/
│   ├── submissions/
│   ├── inspections/
│   └── authority_verification/
│
├── regulatory_relationships/
│   ├── supervisory_relationships/
│   ├── designated_contacts/
│   ├── regulatory_engagement/
│   ├── consultations/
│   ├── correspondence_references/
│   └── relationship_history/
│
└── regulatory_commitments/
    ├── commitments_register/
    ├── undertakings/
    ├── remediation_commitments/
    ├── reporting_commitments/
    ├── completion_requirements/
    └── evidence_references/
```

The identity of an authority shall remain owned by `common/jurisdiction/`. These directories shall describe Vimbai's relationship with that authority.

### 11\. Licences, registrations and certifications

```text
regulatory/
├── licences/
│   ├── register/
│   ├── classifications/
│   ├── requirements/
│   ├── eligibility/
│   ├── applications/
│   │   ├── requirements/
│   │   ├── submission_references/
│   │   └── decision_references/
│   ├── issued/
│   ├── conditions/
│   ├── restrictions/
│   ├── exemptions/
│   ├── amendments/
│   ├── renewals/
│   ├── expirations/
│   ├── suspensions/
│   ├── revocations/
│   ├── transfers/
│   ├── surrender/
│   └── verification/
│
├── registrations/
│   ├── corporate/
│   ├── taxation/
│   ├── data_protection/
│   ├── digital_services/
│   ├── software_providers/
│   ├── employers/
│   ├── intellectual_property/
│   ├── foreign_suppliers/
│   ├── local_representatives/
│   ├── renewals/
│   └── verification/
│
├── certifications/
│   ├── information_security/
│   ├── privacy/
│   ├── quality/
│   ├── quality_management/
│   ├── business_continuity/
│   ├── software/
│   ├── cloud/
│   ├── fiscalisation/
│   ├── electronic_invoicing/
│   ├── accessibility/
│   ├── cryptography/
│   ├── assurance/
│   ├── independent_assurance/
│   ├── scope/
│   ├── renewals/
│   └── verification/
│
├── regulatory_exemptions/
│   ├── statutory/
│   ├── activity_based/
│   ├── entity_based/
│   ├── threshold_based/
│   ├── temporary/
│   ├── conditional/
│   └── evidence/
│
├── regulatory_exceptions/
│   ├── authorised_deviations/
│   ├── exceptional_permissions/
│   ├── conditions/
│   └── expiration/
│
└── regulatory_dependencies/
    ├── licence_dependencies/
    ├── registration_dependencies/
    ├── certification_dependencies/
    ├── entity_dependencies/
    ├── partner_dependencies/
    └── dependency_graphs/
```

Each licence, registration or certification shall have one canonical record. Other directories shall contain references or generated views.

### 12\. Market access and regulatory perimeter

```text
regulatory/
├── market_access/
│   ├── market_assessments/
│   ├── entry_requirements/
│   ├── eligibility/
│   ├── authorisations/
│   ├── restrictions/
│   ├── prohibited_activities/
│   ├── restricted_activities/
│   ├── conditional_activities/
│   ├── market_entry/
│   ├── market_exit/
│   ├── distribution/
│   ├── local_presence/
│   └── cross_border_services/
│
├── regulatory_perimeter/
│   ├── activity_classifications/
│   ├── regulated_activities/
│   ├── unregulated_activities/
│   ├── professional_services/
│   ├── financial_services/
│   ├── software_services/
│   ├── excluded_activities/
│   ├── boundary_assessments/
│   └── perimeter_determinations/
│
├── product_authorisation/
│   ├── product_references/
│   ├── service_references/
│   ├── classifications/
│   ├── regulated_activities/
│   ├── unregulated_activities/
│   ├── approval_requirements/
│   ├── regulatory_assessments/
│   ├── product_changes/
│   ├── release_clearance/
│   └── withdrawal/
│
└── regulatory_applicability/
    ├── entity_applicability/
    ├── jurisdiction_applicability/
    ├── activity_applicability/
    ├── customer_applicability/
    ├── deployment_applicability/
    ├── temporal_applicability/
    └── determinations/
```

No country shall be marked as authorized merely because it has a configuration package.

### 13\. Feature-level regulatory authorization

```text
regulatory/
├── feature_permissions/
│   ├── accounting/
│   ├── taxation/
│   ├── payroll/
│   ├── invoicing/
│   ├── banking_integrations/
│   ├── financial_integrations/
│   ├── investment/
│   ├── insurance/
│   ├── cloud_services/
│   ├── offline_services/
│   └── capability_references/
│
└── regulatory_capabilities/
    ├── feature_references/
    ├── jurisdiction_permissions/
    ├── licence_dependencies/
    ├── certification_dependencies/
    ├── conditions/
    ├── restrictions/
    ├── offline_permissions/
    │   ├── offline_operation.yaml
    │   ├── policy_validity.yaml
    │   ├── signed_policy_requirements.yaml
    │   ├── stale_policy_handling.yaml
    │   ├── restricted_operations.yaml
    │   ├── emergency_operation.yaml
    │   ├── customer_data_access.yaml
    │   └── reconnection_requirements.yaml
    ├── deployment_permissions/
    ├── activation_manifests/
    ├── emergency_restrictions/
    └── authorisation_verification/
```

`feature_permissions/` shall be a product-oriented view of the canonical regulatory authorization records.

`platform/capabilities/` shall remain responsible for runtime capability enforcement.

### 14\. Regulatory intelligence and legislative changes

```text
regulatory/
├── regulatory_intelligence/
│   ├── source_registry/
│   ├── monitoring/
│   ├── consultations/
│   ├── proposed_legislation/
│   ├── enacted_legislation/
│   ├── change_detection/
│   ├── impact_assessments/
│   ├── transition_periods/
│   └── change_notifications/
│
├── regulatory_updates/
│   ├── monitoring/
│   ├── amendments/
│   ├── impact_assessments/
│   ├── effective_dates/
│   └── transition_periods/
│
├── regulatory_change_control/
│   ├── proposed_changes/
│   ├── reviewed_changes/
│   ├── approved_changes/
│   ├── rejected_changes/
│   ├── emergency_changes/
│   └── change_history/
│
├── change_management/
│   ├── classifications/
│   ├── materiality/
│   ├── impact_assessments/
│   ├── implementation_dependencies/
│   ├── transition_plans/
│   ├── backward_compatibility/
│   ├── emergency_changes/
│   ├── approval_requirements/
│   ├── rollout_requirements/
│   └── post_implementation_review/
│
├── regulatory_impact/
│   ├── product_impact/
│   ├── customer_impact/
│   ├── operational_impact/
│   ├── infrastructure_impact/
│   ├── financial_impact/
│   └── legal_entity_impact/
│
└── regulatory_materiality/
    ├── assessment_criteria/
    ├── material_changes/
    ├── nonmaterial_changes/
    └── determinations/
```

Intelligence may identify potential changes. It shall not automatically transform unreviewed legislation into approved legal permissions.

### 15\. Regulatory obligations and thresholds

```text
regulatory/
├── obligations/
│   ├── recurring/
│   ├── event_driven/
│   ├── conditional/
│   ├── reporting/
│   ├── disclosures/
│   ├── disclosure/
│   ├── recordkeeping/
│   ├── retention/
│   ├── deadlines/
│   ├── completion_evidence/
│   └── obligation_dependencies/
│
└── regulatory_thresholds/
    ├── revenue/
    ├── turnover/
    ├── customer_population/
    ├── data_subject_population/
    ├── employee_population/
    ├── transaction_volume/
    ├── market_share/
    ├── geographic_presence/
    ├── asset_values/
    ├── infrastructure_scale/
    ├── reporting_thresholds/
    ├── registration_thresholds/
    ├── certification_thresholds/
    └── threshold_crossing/
```

Threshold definitions shall include their legal basis, applicable entity, measurement period, unit, currency where applicable, effective dates and comparison semantics.

The actual measurements shall be obtained from authoritative Accounting, Analytics, HR, Identity and other relevant components.

### 16\. Corporate taxation and commercial restrictions

```text
regulatory/
├── corporate_taxation/
│   ├── tax_residency/
│   ├── permanent_establishments/
│   ├── digital_services_tax/
│   ├── vat/
│   ├── gst/
│   ├── sales_tax/
│   ├── withholding_tax/
│   ├── corporate_income_tax/
│   ├── transfer_pricing/
│   ├── double_taxation/
│   ├── marketplace_obligations/
│   └── foreign_supplier_obligations/
│
├── commercial_restrictions/
│   ├── foreign_currency_pricing/
│   ├── local_currency_requirements/
│   ├── exchange_controls/
│   ├── price_disclosures/
│   ├── price_regulation/
│   ├── subscription_restrictions/
│   ├── automatic_renewal_restrictions/
│   ├── marketplace_restrictions/
│   ├── cross_border_sales/
│   ├── foreign_supplier_restrictions/
│   ├── commercial_sanctions/
│   ├── restricted_customers/
│   ├── restricted_territories/
│   └── lawful_exemptions/
│
├── regulatory_costs/
│   ├── application_fees/
│   ├── licence_fees/
│   ├── renewal_fees/
│   ├── certification_fees/
│   ├── compliance_costs/
│   └── budget_references/
│
└── regulatory_economics/
    ├── market_entry_costs/
    ├── continuing_operation_costs/
    ├── regulatory_cost_assumptions/
    ├── market_feasibility/
    └── financial_assessment_references/
```

This component shall define Vimbai's own applicable tax obligations. Taxation calculations, financial forecasting, budgeting and accounting entries shall remain outside this directory.

### 17\. Privacy, data sovereignty and lawful access

```text
regulatory/
├── privacy/
│   ├── controller_obligations/
│   ├── processor_obligations/
│   ├── lawful_processing/
│   ├── consent_requirements/
│   ├── children/
│   ├── sensitive_data/
│   ├── impact_assessments/
│   ├── data_subject_rights/
│   ├── breach_notifications/
│   └── privacy_representatives/
│
├── data_sovereignty/
│   ├── residency/
│   ├── localisation/
│   ├── data_residency/
│   ├── data_localisation/
│   ├── cross_border_transfers/
│   ├── adequacy_decisions/
│   ├── transfer_mechanisms/
│   ├── sovereign_cloud/
│   ├── self_hosting/
│   ├── retention/
│   ├── government_access/
│   └── lawful_disclosure/
│
├── lawful_access/
│   ├── government_requests/
│   ├── court_orders/
│   ├── subpoenas/
│   ├── search_warrants/
│   ├── regulatory_information_requests/
│   ├── preservation_orders/
│   ├── disclosure_requirements/
│   ├── confidentiality_orders/
│   ├── jurisdiction_verification/
│   ├── legal_review/
│   ├── request_challenges/
│   ├── customer_notification/
│   ├── disclosure_minimisation/
│   ├── transparency_reporting/
│   └── evidence_references/
│
└── digital_rights/
    ├── data_ownership/
    ├── data_access/
    ├── data_portability/
    ├── data_correction/
    ├── data_deletion/
    ├── processing_restrictions/
    ├── automated_decision_rights/
    ├── subscription_cancellation/
    ├── account_termination/
    ├── software_interoperability/
    ├── accessibility_rights/
    ├── service_discontinuation/
    ├── customer_migration/
    └── complaint_resolution/
```

Vimbai shall not introduce universal decryption keys or unrestricted access to encrypted customer books as a convenience for regulatory administration.

Any legal requirement incompatible with a deployment's privacy architecture shall trigger an applicability and market-access reassessment.

### 18\. Cybersecurity and software regulation

```text
regulatory/
├── cybersecurity/
│   ├── mandatory_controls/
│   ├── vulnerability_disclosure/
│   ├── incident_reporting/
│   ├── software_supply_chain/
│   ├── secure_development/
│   ├── critical_infrastructure/
│   ├── cryptographic_requirements/
│   └── security_update_obligations/
│
├── software/
│   ├── SOFTWARE-REGULATION.md
│   ├── product_safety/
│   ├── software_liability/
│   ├── digital_product_conformity/
│   ├── software_certification/
│   ├── software_distribution/
│   ├── software_importation/
│   ├── software_exportation/
│   ├── encryption_controls/
│   ├── vulnerability_management/
│   ├── mandatory_security_updates/
│   ├── software_bill_of_materials/
│   ├── component_licensing/
│   ├── dependency_compliance/
│   ├── software_provenance/
│   ├── end_of_support/
│   ├── product_recalls/
│   ├── digital_warranties/
│   ├── interoperability_requirements/
│   └── customer_rights/
│
└── security/
    ├── classification/
    ├── access_requirements/
    ├── signing_requirements/
    ├── trust_policies/
    ├── disclosure_controls/
    ├── confidentiality_requirements/
    ├── evidence_protection/
    ├── anti_rollback_requirements/
    └── cryptographic_agility/
```

These directories shall contain regulatory control requirements and evidence references. They shall not implement cryptographic algorithms, access-control systems or vulnerability scanners.

### 19\. Consumer protection, competition and accessibility

```text
regulatory/
├── consumer_protection/
│   ├── pricing_disclosures/
│   ├── subscriptions/
│   ├── automatic_renewals/
│   ├── cancellations/
│   ├── refunds/
│   ├── cooling_off_periods/
│   ├── advertising/
│   ├── complaints/
│   ├── unfair_contract_terms/
│   └── digital_product_rights/
│
├── competition/
│   ├── competition_law/
│   ├── antitrust/
│   ├── market_conduct/
│   ├── distribution_restrictions/
│   ├── interoperability/
│   └── unfair_business_practices/
│
├── accessibility/
│   ├── disability_access/
│   ├── digital_accessibility/
│   ├── public_sector_requirements/
│   ├── conformance_statements/
│   └── accessibility_exemptions/
│
└── customer_classifications/
    ├── classification_references/
    ├── applicability_rules/
    ├── protected_customer_groups/
    ├── regulated_organisations/
    ├── public_institutions/
    ├── critical_infrastructure/
    ├── enhanced_requirements/
    └── customer_specific_exemptions/
```

Customer classifications shall reference the existing Identity, Tenancy, Books and Classification infrastructure.

### 20\. Intellectual property and contractual obligations

```text
regulatory/
├── intellectual_property/
│   ├── trademarks/
│   ├── copyrights/
│   ├── patents/
│   ├── trade_secrets/
│   ├── software_licences/
│   ├── third_party_licences/
│   ├── open_source_obligations/
│   └── infringement_claims/
│
├── contractual_obligations/
│   ├── regulatory_clauses/
│   ├── mandatory_contract_terms/
│   ├── prohibited_contract_terms/
│   ├── outsourcing_clauses/
│   ├── data_processing_clauses/
│   ├── audit_rights/
│   ├── regulator_access_rights/
│   ├── subcontracting_conditions/
│   ├── service_continuity/
│   ├── termination_requirements/
│   ├── governing_law/
│   ├── dispute_jurisdiction/
│   └── contractual_compliance/
│
├── regulatory_liability/
│   ├── corporate_liability/
│   ├── product_liability/
│   ├── professional_liability/
│   ├── contractual_exposure/
│   └── liability_assessments/
│
└── regulatory_insurance/
    ├── mandatory_insurance/
    ├── coverage_requirements/
    ├── insurance_evidence/
    └── renewal_requirements/
```

The authoritative customer-facing legal agreements shall remain in `legal-and-policies/`.

### 21\. Sector-specific regulatory requirements

```text
regulatory/sectoral/
├── accounting/
├── taxation/
├── banking/
├── insurance/
├── investments/
├── pensions/
├── healthcare/
├── education/
├── transport/
├── agriculture/
├── manufacturing/
├── government/
├── nonprofit/
├── telecommunications/
├── energy/
├── utilities/
├── retail/
├── wholesale/
├── logistics/
├── construction/
├── mining/
├── hospitality/
├── real_estate/
├── professional_services/
├── critical_infrastructure/
├── environmental/
└── financial_services/
    ├── REGULATORY-PERIMETER.md
    ├── non_custodial_policy.yaml
    ├── regulated_activity_assessments/
    ├── accounting_software/
    ├── financial_information/
    ├── bank_data_access/
    ├── payment_observation/
    ├── transaction_reconciliation/
    ├── investment_information/
    ├── insurance_information/
    ├── licensed_partner_requirements/
    ├── prohibited_business_activities/
    ├── jurisdictional_determinations/
    ├── anti_money_laundering/
    └── counter_terrorist_financing/
```

These directories shall assess the obligations imposed on Vimbai as a supplier to each industry. They shall not duplicate the industry-specific business processing performed by the corresponding domains.

### 22\. Emerging technology and electronic transactions

```text
regulatory/
├── emerging_technology/
│   ├── artificial_intelligence/
│   ├── automated_decisions/
│   ├── biometrics/
│   ├── digital_identity/
│   ├── distributed_systems/
│   ├── cryptographic_technology/
│   └── emerging_regulations/
│
├── electronic_transactions/
│   ├── electronic_records/
│   ├── electronic_signatures/
│   ├── electronic_seals/
│   ├── trust_services/
│   ├── electronic_contracting/
│   ├── electronic_archiving/
│   ├── records_admissibility/
│   └── electronic_evidence/
│
└── digital_platform_regulation/
    ├── platform_classification/
    ├── online_service_obligations/
    ├── algorithmic_accountability/
    ├── platform_transparency/
    └── applicability_determinations/
```

The presence of these directories does not imply that Vimbai intends to become a regulated trust service provider, telecommunications provider or AI provider. They establish the ability to assess applicability.

### 23\. Government and institutional market access

```text
regulatory/public_sector/
├── government_procurement/
├── approved_supplier_registration/
├── government_vendor_certification/
├── public_sector_security/
├── national_security_requirements/
├── classified_information/
├── sovereign_deployment/
├── local_content_requirements/
├── domestic_ownership_requirements/
├── public_records/
├── freedom_of_information/
├── public_sector_accessibility/
├── government_cloud_requirements/
├── critical_infrastructure/
├── international_organisations/
└── institutional_accreditation/
```

Public-sector authorization shall be evaluated separately from ordinary consumer and commercial market access.

### 24\. Distribution and deployment

```text
regulatory/
├── distribution/
│   ├── direct_distribution/
│   ├── websites/
│   ├── mobile_applications/
│   ├── desktop_applications/
│   ├── application_marketplaces/
│   │   ├── google_play/
│   │   ├── apple_app_store/
│   │   ├── microsoft_store/
│   │   └── other_marketplaces/
│   ├── enterprise_distribution/
│   ├── offline_distribution/
│   ├── physical_distribution/
│   ├── reseller_distribution/
│   ├── original_equipment_manufacturers/
│   ├── white_label_distribution/
│   ├── software_development_kits/
│   ├── application_programming_interfaces/
│   └── embedded_distribution/
│
└── deployment/
    ├── local_device/
    ├── offline/
    ├── on_premises/
    ├── self_hosted/
    ├── public_cloud/
    ├── private_cloud/
    ├── hybrid_cloud/
    ├── sovereign_cloud/
    ├── distributed/
    ├── federated/
    ├── edge/
    ├── air_gapped/
    ├── multi_region/
    ├── disaster_recovery/
    └── cross_border_replication/
```

Marketplace contractual requirements shall be distinguished from statutory regulatory requirements.

Deployment authorization shall include backups, logs, caches, telemetry, support access, external integrations and disaster recovery locations.

### 25\. Third-party regulation and supply chain

```text
regulatory/
├── third_party_regulation/
│   ├── suppliers/
│   ├── subprocessors/
│   ├── distributors/
│   ├── resellers/
│   ├── app_marketplaces/
│   ├── cloud_providers/
│   ├── integration_partners/
│   ├── due_diligence/
│   └── outsourcing_requirements/
│
└── supply_chain/
    ├── software_dependencies/
    ├── hardware_dependencies/
    ├── infrastructure_providers/
    ├── cloud_providers/
    ├── external_data_providers/
    ├── artificial_intelligence_providers/
    ├── subcontractors/
    ├── foreign_suppliers/
    ├── supplier_jurisdictions/
    ├── supplier_certifications/
    ├── restricted_suppliers/
    ├── concentration_risk/
    ├── supply_chain_transparency/
    └── supplier_exit_requirements/
```

Vimbai shall not automatically inherit the regulatory permissions of a third-party integration provider.

### 26\. Regulatory conflicts and equivalence

```text
regulatory/
├── regulatory_conflicts/
│   ├── conflicts_of_law/
│   ├── overlapping_jurisdictions/
│   ├── extraterritorial_application/
│   ├── conflicting_data_requirements/
│   ├── conflicting_retention_requirements/
│   ├── conflicting_disclosure_requirements/
│   ├── conflicting_sanctions/
│   ├── treaty_precedence/
│   ├── statutory_precedence/
│   ├── contractual_conflicts/
│   ├── legal_determinations/
│   ├── escalation_requirements/
│   └── resolution_evidence/
│
└── regulatory_equivalence/
    ├── equivalent_frameworks/
    ├── recognition_conditions/
    ├── equivalence_determinations/
    └── equivalence_evidence/
```

Conflicting laws shall require an approved legal determination. The runtime must not invent legal precedence.

### 27\. Regulatory risk, reporting and incidents

```text
regulatory/
├── regulatory_risk/
│   ├── risk_register_references/
│   ├── exposure_assessments/
│   ├── jurisdictional_risks/
│   ├── product_risks/
│   ├── enforcement_risks/
│   ├── mitigation/
│   └── residual_risk/
│
├── regulatory_reporting/
│   ├── statutory_returns/
│   ├── periodic_reports/
│   ├── incident_reports/
│   ├── regulatory_disclosures/
│   ├── submission_requirements/
│   ├── acknowledgements/
│   └── corrections/
│
└── regulatory_incidents/
    ├── violations/
    ├── breaches/
    ├── nonconformities/
    ├── investigations/
    ├── notifications/
    ├── remediation/
    └── closure/
```

Operational risk records, incident workflows and reporting execution shall remain within their existing authoritative services.

### 28\. Enforcement, inspections and dispute resolution

```text
regulatory/
├── enforcement/
│   ├── warnings/
│   ├── notices/
│   ├── directives/
│   ├── penalties/
│   ├── restrictions/
│   ├── corrective_orders/
│   └── enforcement_history/
│
├── inspections/
│   ├── inspection_requirements/
│   ├── supervisory_visits/
│   ├── information_requests/
│   ├── evidence_requirements/
│   ├── inspection_preparation/
│   ├── inspection_findings/
│   ├── management_responses/
│   ├── corrective_action_requirements/
│   ├── follow_up_reviews/
│   └── inspection_closure/
│
└── dispute_resolution/
    ├── administrative_appeals/
    ├── judicial_reviews/
    ├── arbitration/
    ├── litigation/
    ├── settlements/
    └── decisions/
```

Regulatory penalties and other financial consequences shall be recorded through Vimbai's existing Accounting and Ledger Core infrastructure, not through an independent regulatory ledger.

### 29\. Regulatory sandboxes and simulation

```text
regulatory/
├── regulatory_sandboxes/
│   ├── eligibility/
│   ├── applications/
│   ├── permissions/
│   ├── limitations/
│   ├── evaluations/
│   └── graduation/
│
└── regulatory_simulation/
    ├── REGULATORY-SIMULATION-DESIGN.md
    ├── scenarios/
    │   ├── new_country_entry/
    │   ├── new_product_launch/
    │   ├── licence_expiration/
    │   ├── licence_revocation/
    │   ├── legislation_changes/
    │   ├── revenue_growth/
    │   ├── customer_growth/
    │   ├── corporate_restructuring/
    │   ├── infrastructure_relocation/
    │   └── market_withdrawal/
    ├── assumptions/
    ├── expected_outcomes/
    ├── impact_models/
    ├── scenario_evidence/
    └── acceptance_criteria/
```

Simulation outputs shall never be accepted as actual regulatory authorization.

### 30\. Regulatory assurance and transparency

```text
regulatory/
├── regulatory_assurance/
│   ├── control_mappings/
│   ├── compliance_assessments/
│   ├── independent_reviews/
│   ├── audit_references/
│   ├── attestations/
│   ├── findings/
│   └── corrective_actions/
│
├── regulatory_transparency/
│   ├── public_licence_register/
│   ├── public_certification_register/
│   ├── supported_jurisdictions/
│   ├── authorised_services/
│   ├── regulatory_disclosures/
│   ├── transparency_reports/
│   ├── government_request_reports/
│   ├── privacy_reports/
│   ├── security_assurance_reports/
│   ├── compliance_statements/
│   ├── public_verification/
│   └── disclosure_approval/
│
└── regulatory_completeness_certification/
    ├── assessment_requirements/
    ├── coverage_requirements/
    ├── independent_verification/
    ├── unresolved_exceptions/
    └── readiness_attestations/
```

Internal readiness attestations shall not be represented as government-issued certifications.

### 31\. Regulatory continuity, resilience and emergency management

```text
regulatory/
├── regulatory_continuity/
│   ├── emergency_permissions/
│   ├── regulatory_disruptions/
│   ├── licence_disruptions/
│   ├── service_continuity/
│   ├── customer_protection/
│   ├── recovery/
│   └── succession/
│
├── regulatory_resilience/
│   ├── authority_unavailability/
│   ├── policy_distribution_failure/
│   ├── evidence_unavailability/
│   ├── regulatory_service_disruption/
│   ├── trust_compromise/
│   └── recovery_requirements/
│
├── emergency/
│   ├── emergency_legislation/
│   ├── temporary_restrictions/
│   ├── emergency_authorisations/
│   ├── regulatory_shutdowns/
│   ├── sanctions_changes/
│   ├── licence_suspensions/
│   ├── infrastructure_prohibitions/
│   ├── emergency_communications/
│   ├── customer_protection/
│   ├── temporary_exemptions/
│   ├── controlled_degradation/
│   └── restoration_requirements/
│
└── regulatory_exit/
    ├── withdrawal_plans/
    ├── customer_notifications/
    ├── data_portability/
    ├── subscription_termination/
    ├── refunds/
    ├── record_retention/
    └── licence_surrender/
```

Regulatory restrictions shall be applied to the affected activity, entity, jurisdiction and deployment wherever legally and technically possible.

### 32\. Regulatory localization

```text
regulatory/localisation/
├── authoritative_languages/
├── legal_translations/
├── certified_translations/
├── terminology_references/
├── local_disclosures/
├── statutory_notices/
├── local_document_formats/
├── local_signature_requirements/
├── translation_verification/
└── linguistic_precedence/
```

General translation and localization shall remain owned by `common/internationalisation/`.

### 33\. Evidence and traceability

```text
regulatory/
├── evidence/
│   ├── public_records/
│   ├── legal_sources/
│   ├── source_references/
│   ├── document_hashes/
│   ├── evidence_manifests/
│   ├── chain_of_custody/
│   ├── attestations/
│   └── verification/
│
├── traceability/
│   ├── legislation_to_requirements/
│   ├── requirements_to_controls/
│   ├── controls_to_components/
│   ├── components_to_tests/
│   ├── tests_to_evidence/
│   ├── evidence_to_authorisations/
│   ├── dependency_mappings/
│   ├── coverage_matrices/
│   └── unresolved_requirements/
│
└── completeness/
    ├── jurisdiction_coverage/
    ├── product_coverage/
    ├── service_coverage/
    ├── feature_coverage/
    ├── legal_entity_coverage/
    ├── deployment_coverage/
    ├── obligation_coverage/
    ├── evidence_coverage/
    ├── control_coverage/
    ├── assessment_gaps/
    ├── unresolved_questions/
    └── completeness_reports/
```

The Git repository shall contain public evidence, approved non-confidential records and protected evidence references. Confidential regulatory evidence shall remain in an appropriately secured records system.

### 34\. Policy-as-data, schemas and manifests

```text
regulatory/
├── policy_as_data/
│   ├── POLICY-AS-DATA-CONTRACT.md
│   ├── specifications/
│   ├── schemas/
│   ├── applicability_expressions/
│   ├── obligation_definitions/
│   ├── permission_definitions/
│   ├── prohibition_definitions/
│   ├── conditional_requirements/
│   ├── temporal_constraints/
│   ├── jurisdiction_constraints/
│   ├── entity_constraints/
│   ├── evidence_requirements/
│   ├── conformance_fixtures/
│   └── compatibility/
│
├── schemas/
│   ├── jurisdiction/
│   ├── legislation/
│   ├── legal_entity_reference/
│   ├── licence/
│   ├── registration/
│   ├── certification/
│   ├── exemption/
│   ├── obligation/
│   ├── authorisation/
│   ├── regulatory_threshold/
│   ├── regulatory_determination/
│   ├── regulatory_conflict/
│   ├── regulatory_change/
│   ├── regulatory_incident/
│   ├── evidence/
│   ├── regulatory_manifest/
│   └── schema_compatibility/
│
├── manifests/
│   ├── source_manifests/
│   ├── jurisdiction_manifests/
│   ├── regulatory_manifests/
│   ├── release_manifests/
│   ├── signed_manifests/
│   ├── dependency_manifests/
│   └── revocation_manifests/
│
├── templates/
│   ├── country_assessment/
│   ├── licence_application/
│   ├── legal_determination/
│   ├── exemption_assessment/
│   ├── product_assessment/
│   ├── market_entry/
│   ├── market_exit/
│   ├── regulatory_report/
│   ├── authorisation_manifest/
│   └── evidence_manifest/
│
├── migrations/
│   ├── schema_migrations/
│   ├── compatibility_requirements/
│   └── migration_verification/
│
└── versioning/
    ├── schema_versions/
    ├── policy_versions/
    ├── regulatory_versions/
    ├── compatibility/
    └── historical_references/
```

Regulatory policy data shall not contain arbitrary executable code.

### 35\. Regulatory observability and knowledge

```text
regulatory/
├── observability/
│   ├── metric_definitions/
│   ├── regulatory_health/
│   ├── obligation_health/
│   ├── authorisation_health/
│   ├── assessment_freshness/
│   ├── evidence_health/
│   ├── policy_distribution_health/
│   ├── regulatory_drift/
│   ├── alert_requirements/
│   └── escalation_requirements/
│
└── knowledge/
    ├── legal_research/
    ├── regulatory_guidance/
    ├── legal_opinions/
    ├── interpretation_history/
    ├── frequently_asked_questions/
    ├── institutional_knowledge/
    ├── lessons_learned/
    ├── regulatory_training/
    ├── officer_competency/
    ├── knowledge_transfer/
    └── succession_requirements/
```

Existing Analytics, Reporting, Automation, Alerts and Notifications shall perform operational monitoring.

### 36\. Long-term regulatory preservation

```text
regulatory/preservation/
├── historical_legislation/
├── historical_authorisations/
├── historical_determinations/
├── institutional_knowledge/
├── governance_continuity/
├── management_succession/
├── archival_formats/
├── long_term_verification/
├── cryptographic_agility/
├── signature_renewal/
├── format_migration/
├── evidence_preservation/
├── disaster_recovery/
└── institutional_handover/
```

No particular document format, regulatory authority, cryptographic algorithm, operating system or storage provider shall be assumed to remain available indefinitely.

### 37\. Validation, verification and testing

```text
regulatory/
├── validation/
│   ├── schema/
│   ├── references/
│   ├── temporal/
│   ├── dependencies/
│   ├── completeness/
│   └── authorisations/
│
├── verification/
│   ├── source_verification/
│   ├── evidence_verification/
│   ├── licence_verification/
│   ├── certification_verification/
│   ├── signature_verification/
│   ├── independent_assurance/
│   └── release_verification/
│
├── tests/
│   ├── schema/
│   ├── integrity/
│   ├── applicability/
│   ├── temporal/
│   ├── jurisdictional/
│   ├── interoperability/
│   ├── security/
│   ├── conformance/
│   ├── source_authenticity/
│   ├── evidence_integrity/
│   ├── licence_validity/
│   ├── licence_expiration/
│   ├── licence_revocation/
│   ├── jurisdiction_resolution/
│   ├── overlapping_jurisdictions/
│   ├── regulatory_conflicts/
│   ├── threshold_crossing/
│   ├── historical_reconstruction/
│   ├── future_effective_rules/
│   ├── policy_rollback/
│   ├── offline_policy_expiration/
│   ├── signature_verification/
│   ├── compromised_authority/
│   ├── unauthorized_activation/
│   ├── cross_entity_isolation/
│   ├── customer_data_preservation/
│   ├── regulatory_disaster_recovery/
│   ├── release_conformance/
│   ├── schema_migration/
│   ├── dependency_failure/
│   ├── incomplete_evidence/
│   └── conflicting_authorisations/
│
└── documentation/
    ├── architecture/
    ├── decisions/
    ├── operating_procedures/
    ├── country_guides/
    └── integration_contracts/
```

These test directories shall contain fixtures, expected results and conformance specifications. Test execution shall use existing repository engineering and Rust testing infrastructure.

### PART IV — REGULATORY DATA ARCHITECTURE

### 38\. Canonical regulatory records

| Record                   | Responsibility                           |
| ------------------------ | ---------------------------------------- |
| RegulatorySource         | Authoritative legal source reference     |
| RegulatoryInstrument     | Legislation, regulation or directive     |
| RegulatoryRequirement    | Individual legal requirement             |
| RegulatoryDetermination  | Approved applicability interpretation    |
| RegulatoryObligation     | Required action or continuing condition  |
| RegulatoryPermission     | Permitted activity                       |
| RegulatoryProhibition    | Prohibited activity                      |
| RegulatoryRestriction    | Conditional limitation                   |
| RegulatoryExemption      | Legally recognized exemption             |
| RegulatoryLicence        | Licence and authorization scope          |
| RegulatoryRegistration   | Registration requirement and evidence    |
| RegulatoryCertification  | Certification and scope                  |
| RegulatoryThreshold      | Effective-dated regulatory threshold     |
| RegulatoryConflict       | Incompatible or overlapping requirements |
| RegulatoryAuthorization  | Approved operating scope                 |
| RegulatoryEvidence       | Evidence and provenance reference        |
| RegulatoryManifest       | Signed regulatory configuration package  |
| RegulatoryDependency     | Relationship between requirements        |
| RegulatoryControlMapping | Mapping to an implementing component     |
| RegulatoryChange         | Versioned regulatory amendment           |
| RegulatoryAssessment     | Reviewed regulatory position             |
| RegulatoryRevocation     | Withdrawal of authorization              |

These are proposed regulatory schema identities, not claims about existing Rust types.

### 39\. Mandatory regulatory record fields

Each applicable record shall support:

```yaml
schema_version: "1.0"

record:
  id: "regulatory-record-reference"
  revision: 1
  record_type: "regulatory_requirement"

  jurisdiction_refs: []
  authority_refs: []
  operating_entity_refs: []
  legal_source_refs: []

  applicability:
    product_refs: []
    capability_refs: []
    customer_class_refs: []
    deployment_refs: []
    distribution_channel_refs: []

  temporal:
    published_at: null
    enacted_at: null
    effective_from: null
    effective_until: null
    recorded_at: null
    verified_at: null
    review_due_at: null

  status: "unassessed"

  conditions: []
  restrictions: []
  dependency_refs: []
  evidence_refs: []
  control_refs: []

  approval_ref: null
  supersedes_ref: null
  integrity_manifest_ref: null
```

This is an illustrative unassessed record. It grants no legal permission.

### 40\. Regulatory temporal model

The architecture shall distinguish:

| Date                | Meaning                                       |
| ------------------- | --------------------------------------------- |
| Publication date    | When the instrument became publicly available |
| Enactment date      | When it was formally enacted                  |
| Commencement date   | When the law commenced                        |
| Effective date      | When a specific requirement applies           |
| Compliance deadline | When compliance must be achieved              |
| Transition period   | Permitted implementation interval             |
| Expiration date     | When authorization expires                    |
| Repeal date         | When legislation is repealed                  |
| Discovery date      | When Vimbai became aware of the requirement   |
| Recording date      | When the record entered Vimbai's system       |
| Verification date   | When the evidence was verified                |
| Review date         | When applicability must be reassessed         |

Both legal effective time and system recording time shall be preserved.

Historical regulatory assessments must remain reproducible without overwriting earlier decisions.

### PART V — REGULATORY DECISION SEMANTICS

### 41\. Authorization states

| State                   | Meaning                                              |
| ----------------------- | ---------------------------------------------------- |
| Permitted               | Approved legal determination permits the activity    |
| PermittedWithConditions | Specific conditions apply                            |
| Exempt                  | Verified exemption applies                           |
| LicenceRequired         | Licence must be obtained                             |
| RegistrationRequired    | Registration must be completed                       |
| CertificationRequired   | Certification must be obtained                       |
| ApprovalRequired        | Additional approval is required                      |
| Restricted              | Activity is limited                                  |
| Prohibited              | Activity is prohibited                               |
| Suspended               | Authorization is temporarily suspended               |
| Expired                 | Authorization has expired                            |
| Revoked                 | Authorization has been withdrawn                     |
| UnderReview             | Assessment is in progress                            |
| Indeterminate           | Insufficient verified evidence                       |
| ConflictingRequirements | Unresolved legal conflict                            |
| NotApplicable           | Requirement does not apply                           |
| OutsideBusinessScope    | Activity is outside Vimbai's approved business scope |

Licence lifecycle states, legal determinations, compliance status and runtime enforcement decisions shall be modeled separately. They must not be collapsed into one overloaded status field.

### 42\. Authorization dimensions

A regulatory authorization shall be scoped to the relevant combination of:

* Operating legal entity.

* Applicable jurisdictions.

* Product, service and feature.

* Book and customer classification.

* Distribution channel.

* Deployment model.

* Data processing and storage locations.

* Licence, registration and certification dependencies.

* Applicable time.

* Approved legal interpretation.

* Evidence and control verification.

An authorization issued to one operating entity shall not automatically authorize another.

### 43\. Regulatory authorization manifest

```yaml
schema_version: "1.0"

authorization:
  id: "example-authorization"
  status: "under_review"

  operating_entity_ref: "entity-reference"
  jurisdiction_refs: []
  product_ref: "catalog-product-reference"

  activities:
    - capability_ref: "personal-accounting"
      determination: "indeterminate"

    - capability_ref: "offline-books"
      determination: "indeterminate"

    - capability_ref: "cloud-storage"
      determination: "indeterminate"

  deployment_refs: []
  customer_class_refs: []
  distribution_channel_refs: []

  licence_refs: []
  registration_refs: []
  certification_refs: []
  exemption_refs: []
  legal_basis_refs: []

  conditions: []
  restrictions: []
  control_refs: []

  effective_from: null
  effective_until: null

  evidence_manifest_ref: null
  approval_ref: null
  signature_ref: null
```

The manifest shall be validated before distribution. An unsigned or unapproved manifest shall not enable a regulated operation.

### 44\. Runtime authorization architecture

Regulatory sources and legal assessments

Official sources, qualified review and applicability determinations

Vimbai/regulatory/

Approved regulatory policies and signed authorization manifests

platform/reference-data/

Verified versioned distribution

Jurisdiction context

Regulatory authorization

Commercial entitlement

Security authorization

Deployment eligibility

Operational capability

platform/capabilities/

Resolve and enforce operational availability

Authorized Vimbai operation

Execution through existing authoritative services

A commercial subscription shall never override a regulatory restriction.

### PART VI — LICENCE AND OBLIGATION LIFECYCLE

### 45\. Licence lifecycle

```text
Identified
    ↓
Applicability assessed
    ↓
Eligibility verified
    ↓
Application prepared
    ↓
Application approved internally
    ↓
Submitted
    ↓
Authority decision received
    ├── Rejected
    ├── Further information required
    └── Issued
          ↓
      Evidence verified
          ↓
      Conditions satisfied
          ↓
      Authorization approved
          ↓
      Continuing monitoring
          ├── Amendment
          ├── Renewal
          ├── Expiration
          ├── Suspension
          ├── Revocation
          └── Surrender
```

An issued licence shall not automatically enable an operation if its conditions or additional prerequisites remain unsatisfied.

### 46\. Regulatory obligation lifecycle

```text
Identified
    ↓
Applicability reviewed
    ↓
Responsible entity assigned
    ↓
Control requirements established
    ↓
Implementation referenced
    ↓
Evidence collected
    ↓
Independent verification
    ↓
Completion approved
    ↓
Continuing compliance monitored
```

Existing Compliance, Workflow and Automation services shall manage the execution of this lifecycle.

### 47\. Regulatory change lifecycle

1

Discover official regulatory change

2

Verify source authenticity

3

Assess applicability and materiality

4

Identify affected entities and capabilities

5

Obtain qualified legal review

6

Approve revised requirements

7

Validate and sign configuration

8

Distribute through reference-data

9

Enforce through responsible components

10

Verify operational compliance

A change in legislation should not require an application release unless new technical behavior is necessary.

### PART VII — FINANCIAL REGULATORY BOUNDARIES

### 48\. Non-custodial operating model

Vimbai shall remain primarily a software and information-management provider.

| Activity                            | Proposed business scope             |
| ----------------------------------- | ----------------------------------- |
| Recording financial transactions    | Supported                           |
| Accounting and financial reporting  | Supported                           |
| Bank statement imports              | Subject to applicability            |
| External transaction reconciliation | Supported                           |
| Financial calculations              | Supported                           |
| Observing external payment status   | Subject to applicability            |
| Bank account data aggregation       | Requires jurisdictional assessment  |
| Fiscal invoice issuance             | Subject to applicable certification |
| Investment information              | Subject to regulatory perimeter     |
| Insurance information               | Subject to regulatory perimeter     |
| Holding customer funds              | Outside business scope              |
| Accepting customer deposits         | Outside business scope              |
| Transmitting customer funds         | Outside business scope              |
| Issuing electronic money            | Outside business scope              |
| Executing investment orders         | Outside business scope              |

Non-custodial status alone shall not be treated as proof that an activity is exempt from financial regulation.

### 49\. Ledger Core independence

`regulatory/` shall never:

* Implement double-entry accounting.

* Maintain an independent financial ledger.

* Calculate account balances.

* Modify posted transactions.

* Rewrite historical financial records.

* Implement monetary arithmetic.

* Create independent financial transaction identifiers.

* Implement transaction concurrency or persistence.

* Bypass Ledger Core authorization and integrity guarantees.

Regulatory costs, licence fees, penalties, taxes and related financial events shall be recorded using the existing financial architecture.

### PART VIII — SECURITY, OFFLINE OPERATION AND RESILIENCE

### 50\. Regulatory trust architecture

The regulatory architecture shall require:

| Guarantee                | Requirement                                 |
| ------------------------ | ------------------------------------------- |
| Authenticity             | Verify sources and approved manifests       |
| Integrity                | Detect unauthorized modifications           |
| Provenance               | Preserve legal and evidence origins         |
| Confidentiality          | Protect sensitive records                   |
| Accountability           | Identify approving authorities              |
| Temporal correctness     | Apply requirements at the correct time      |
| Anti-rollback            | Prevent unauthorized policy downgrades      |
| Revocation               | Withdraw compromised or invalid permissions |
| Cryptographic agility    | Support replacement of algorithms           |
| Recoverability           | Restore verified regulatory configurations  |
| Independent verification | Permit authorized external review           |

A valid cryptographic signature proves authenticity and integrity within its trust model. It does not prove the legal correctness of the underlying determination.

### 51\. Regulatory threat model

| Threat                             | Required protection                       |
| ---------------------------------- | ----------------------------------------- |
| Fabricated licence                 | Issuer and evidence verification          |
| Unauthorized manifest modification | Integrity and signature validation        |
| Compromised approval authority     | Revocation and controlled reauthorization |
| Expired authorization replay       | Effective-date and validity checks        |
| Policy rollback                    | Version and rollback protection           |
| Cross-entity permission reuse      | Entity-bound authorization                |
| Forged legislation                 | Official-source verification              |
| Unreviewed legal interpretation    | Qualified approval requirement            |
| Confidential evidence disclosure   | Classification and access controls        |
| Stale offline configuration        | Validity-aware restricted operation       |
| Regulatory denial of service       | Controlled degradation                    |
| Malicious policy payload           | Declarative schema validation             |

### 52\. Offline regulatory operation

| Offline condition                  | Required behavior                              |
| ---------------------------------- | ---------------------------------------------- |
| Verified policy remains valid      | Continue authorized operation                  |
| Policy validity uncertain          | Apply approved uncertainty rules               |
| Licence expires                    | Restrict affected activities as required       |
| Policy signature invalid           | Reject configuration                           |
| Regulatory update unavailable      | Use valid cached policy where permitted        |
| Revocation status unavailable      | Apply activity-specific freshness requirements |
| Cloud services unavailable         | Preserve lawful offline functions              |
| Customer requests existing records | Preserve lawful access and export              |

An offline device cannot guarantee awareness of a revocation issued after its last synchronization. The architecture shall explicitly account for this limitation.

High-risk regulated operations may require fresh online verification.

### 53\. Regulatory disaster recovery

Recovery shall preserve:

* Approved regulatory manifests.

* Historical legal determinations.

* Evidence integrity.

* Authorization validity and revocation history.

* Entity and jurisdiction references.

* Approval history.

* Schema compatibility.

* Confidentiality and retention requirements.

Recovery must not silently reactivate expired or revoked authorizations.

### PART IX — INTEGRATION AND NON-DUPLICATION

### 54\. Ownership matrix

| Existing component           | Retained authority                            |
| ---------------------------- | --------------------------------------------- |
| catalog/                     | Product and service definitions               |
| legal-and-policies/          | Legal agreements and customer-facing policies |
| contracts/                   | Existing repository contracts                 |
| common/jurisdiction/         | Jurisdiction and authority identity           |
| common/classification/       | General classifications                       |
| common/standards/            | Standards definitions                         |
| common/calendar/             | Calendar calculations                         |
| common/currency/             | Currency definitions                          |
| common/internationalisation/ | Localization infrastructure                   |
| common/contracts/            | Shared contract primitives                    |
| domains/compliance/          | Operational compliance management             |
| domains/accounting/          | Accounting treatment                          |
| domains/taxation/            | Tax calculations                              |
| domains/audit/               | Audit execution                               |
| domains/risk/                | Risk management                               |
| domains/analytics/           | Analytics processing                          |
| domains/budgeting/           | Budget management                             |
| domains/security/            | Security decisions                            |
| domains/identity/            | Business identity records                     |
| domains/ownership/           | Ownership relationships                       |
| domains/contracts/           | Business contract management                  |
| domains/automation/          | Automation execution                          |
| domains/workflow/            | Workflow and approval execution               |
| domains/reporting/           | Report generation                             |
| domains/human_resources/     | Workforce management                          |
| domains/insurance/           | Insurance processing                          |
| domains/payments/            | Payment records and observations              |
| platform/admin/              | Authorized administration                     |
| platform/identity/           | Platform identity                             |
| platform/access-control/     | Access authorization                          |
| platform/capabilities/       | Operational feature enforcement               |
| platform/monetization/       | Commercial entitlement                        |
| platform/reference-data/     | Reference data distribution                   |
| platform/documents/          | Document processing                           |
| platform/intelligence/       | Intelligence processing                       |
| platform/integrations/       | External connectivity                         |
| platform/events/             | Event infrastructure                          |
| platform/alerts/             | Alert processing                              |
| platform/notifications/      | Notification delivery                         |
| platform/offline-sync/       | Offline synchronization                       |
| platform/tenancy/            | Tenant isolation                              |
| platform/books/              | Book management                               |
| platform/cache/              | Caching infrastructure                        |
| kernel/ledger-core/          | Financial transaction integrity               |
| kernel/ledger-services/      | Ledger service operations                     |
| runtime/                     | Execution and concurrency                     |
| infrastructure/              | Deployment and infrastructure operation       |

These ownership assignments are proposed integration boundaries consistent with the inspected structure and relevant designs. They are not proof that all components currently implement the required behavior.

### 55\. Canonical record reconciliation

The comprehensive directory hierarchy deliberately retains the directory names discussed throughout this conversation. However, the following overlapping directories shall not maintain independent copies of the same records.

| Canonical owner                       | Secondary reference or view                             |
| ------------------------------------- | ------------------------------------------------------- |
| licences/                             | regulatory_exemptions/ for licence exemption references |
| regulatory_capabilities/              | feature_permissions/                                    |
| regulatory_intelligence/              | regulatory_updates/                                     |
| regulatory_change_control/            | change_management/                                      |
| legal_entities/                       | international_presence/ entity references               |
| regulatory_authorities/               | regulatory_relationships/ authority references          |
| regulatory_assurance/                 | regulatory_completeness_certification/                  |
| regulatory_conflicts/                 | Conflict references under regulatory_interpretation/    |
| data_sovereignty/data_residency/      | data_sovereignty/residency/                             |
| data_sovereignty/data_localisation/   | data_sovereignty/localisation/                          |
| obligations/disclosures/              | obligations/disclosure/                                 |
| certifications/quality_management/    | certifications/quality/                                 |
| certifications/independent_assurance/ | certifications/assurance/                               |
| jurisdictions/territories/            | jurisdictions/other_territories/                        |
| schemas/                              | policy_as_data/schemas/ schema references               |

Secondary directories shall contain references, generated indexes or concern-specific documentation. They shall not become competing sources of truth.

### 56\. Integration contracts

The following are proposed logical contracts, not new standalone service implementations.

| Contract                           | Responsible consumer |
| ---------------------------------- | -------------------- |
| RegulatoryJurisdictionContext      | Jurisdiction         |
| RegulatoryRequirementSet           | Compliance           |
| RegulatoryAuthorizationManifest    | Capabilities         |
| RegulatoryCommercialRestrictions   | Monetization         |
| RegulatoryDeploymentConstraints    | Infrastructure       |
| RegulatorySecurityRequirements     | Security             |
| RegulatoryTaxObligationReferences  | Taxation             |
| RegulatoryEvidenceReferences       | Audit and Documents  |
| RegulatoryChangeNotice             | Events               |
| RegulatoryDeadlineRequirements     | Automation           |
| RegulatoryApprovalRequirements     | Workflow             |
| RegulatoryPublicationPackage       | Reference Data       |
| RegulatoryNotificationRequirements | Notifications        |

Integration failures shall produce explicit errors or indeterminate results rather than fabricated permissions.

### PART X — REGULATORY TRACEABILITY AND ASSURANCE

### 57\. End-to-end traceability

Legal source

Official legislation or regulatory instrument

Legal determination

Reviewed interpretation and applicability

Regulatory requirement

Canonical effective-dated requirement

Control mapping

Required organizational or technical control

Implementation

Existing authoritative Vimbai component

Verification

Conformance tests and independent evidence

Authorization

Approved operating scope

Continuous assurance

Monitoring, renewal and reassessment

Every material regulatory restriction should be explainable through this chain.

### 58\. Regulatory readiness levels

| Level | Internal readiness definition                               |
| ----- | ----------------------------------------------------------- |
| R0    | Unassessed                                                  |
| R1    | Requirements identified                                     |
| R2    | Applicability and legal interpretations reviewed            |
| R3    | Required controls and evidence established                  |
| R4    | Applicable authorizations verified                          |
| R5    | Continuing monitoring and independent assurance established |

These levels shall remain internal governance classifications.

Engineering readiness D4 and regulatory readiness R5 are independent objectives.

### 59\. Regulatory completeness

A jurisdiction assessment shall distinguish:

* Unassessed.

* Partially assessed.

* Assessed.

* Evidence incomplete.

* Requirements outstanding.

* Verified.

* Authorized.

* Reassessment required.

A jurisdiction with no recorded regulatory requirements shall not automatically receive a 100% compliance score.

This explicitly addresses the behavior observed in the existing Compliance implementation.

### 60\. Regulatory observability requirements

Management shall be able to obtain indicators for jurisdiction coverage, valid authorizations, upcoming renewals, unresolved requirements, regulatory changes, evidence freshness, threshold exposure, certification validity and regulatory incidents.

### Global regulatory management dashboard

Proposed dashboard — not measured Vimbai regulatory status

Initial country coverage target

### 195

Verified market authorizations

### —

Active licences

### —

Regulatory readiness

### —

Corporate registrations

Not verified

Market access

Not verified

Licence validity

Not verified

Data protection

Not verified

Digital taxation

Not verified

Software certification

Not verified

Regulatory conflicts

Not verified

Continuing assurance

Not verified

The dashboard shall use existing Analytics and Reporting infrastructure.

### PART XI — REGULATORY RELEASE AND VERIFICATION CONTRACT

### 61\. Mandatory conformance scenarios

| Test ID  | Required behavior                                                      |
| -------- | ---------------------------------------------------------------------- |
| REG-T001 | Unknown jurisdiction does not automatically grant regulated access     |
| REG-T002 | Unassessed requirement is not reported as compliant                    |
| REG-T003 | Expired licence cannot authorize a new regulated operation             |
| REG-T004 | Revoked authorization is rejected when revocation is known             |
| REG-T005 | Invalid manifest signature is rejected                                 |
| REG-T006 | Subscription cannot override legal restriction                         |
| REG-T007 | Authorization cannot be transferred between entities without approval  |
| REG-T008 | Historical regulatory decisions remain reproducible                    |
| REG-T009 | Future-effective requirements activate at the correct time             |
| REG-T010 | Conflicting legal requirements produce explicit uncertainty            |
| REG-T011 | Threshold crossing initiates required reassessment                     |
| REG-T012 | Missing evidence prevents unsupported authorization                    |
| REG-T013 | Unauthorized policy rollback is rejected                               |
| REG-T014 | Compromised signing authority can be revoked                           |
| REG-T015 | Offline policy expiry follows approved handling rules                  |
| REG-T016 | Regulatory restriction preserves unrelated lawful operations           |
| REG-T017 | Regulatory failure cannot corrupt Ledger Core                          |
| REG-T018 | Confidential evidence is not exposed through public manifests          |
| REG-T019 | Schema migration preserves historical records                          |
| REG-T020 | New jurisdiction can be introduced without engine redesign             |
| REG-T021 | New book can be introduced without rewriting regulatory infrastructure |
| REG-T022 | Disaster recovery does not restore revoked permissions                 |
| REG-T023 | Marketplace restrictions remain distinct from statutory obligations    |
| REG-T024 | Simulation results cannot enable production authorization              |
| REG-T025 | Regulatory source changes remain traceable                             |
| REG-T026 | Invalid status updates produce explicit validation errors              |
| REG-T027 | Incomplete legal assessments cannot pass release clearance             |
| REG-T028 | Reference indexes cannot override canonical records                    |

### 62\. Regulatory release checklist

### Regulatory release clearance

0/10

Target jurisdictions and operating entities assessed

Product and feature regulatory classifications approved

Applicable licences, registrations and certifications verified

Regulatory conditions and dependencies satisfied

Privacy and data sovereignty requirements reviewed

Digital taxation and consumer protection requirements assessed

Third-party regulatory dependencies verified

Security and offline requirements tested

Authorization manifest validated and signed

Independent evidence and required approvals recorded

This is a proposed verification checklist, not evidence that Vimbai has obtained regulatory clearance.

### PART XII — IMPLEMENTATION ROADMAP

### 63\. Phased implementation

| Phase | Deliverable                                                   |
| ----- | ------------------------------------------------------------- |
| 1     | Root regulatory directory and master design                   |
| 2     | Normative regulatory contracts and ownership manifest         |
| 3     | Canonical regulatory schemas and ontology                     |
| 4     | Jurisdiction package templates                                |
| 5     | Zimbabwe regulatory assessment                                |
| 6     | Legal entity and regulatory authority relationships           |
| 7     | Licence, registration and certification lifecycle definitions |
| 8     | Regulatory perimeter and product classifications              |
| 9     | Feature-level authorization manifests                         |
| 10    | Compliance integration and existing status reconciliation     |
| 11    | Reference Data distribution integration                       |
| 12    | Capabilities and Monetization integration                     |
| 13    | Security and offline regulatory requirements                  |
| 14    | Corporate taxation and commercial restrictions                |
| 15    | Privacy, sovereignty and lawful access                        |
| 16    | Software and distribution regulation                          |
| 17    | Third-party and supply-chain requirements                     |
| 18    | Regulatory intelligence and change management                 |
| 19    | Regulatory conflicts and simulation                           |
| 20    | Regulatory assurance and transparency                         |
| 21    | Continuity, emergency operation and market withdrawal         |
| 22    | Long-term regulatory preservation                             |
| 23    | Worldwide jurisdiction assessments                            |
| 24    | End-to-end conformance verification                           |
| 25    | Independent regulatory assurance and continuing operation     |

### 64\. Zimbabwe initial assessment scope

The first country package shall assess, without presuming applicability:

| Area                    | Initial assessment                                     |
| ----------------------- | ------------------------------------------------------ |
| Corporate registration  | Operating entity and incorporation requirements        |
| Taxation                | ZIMRA registration and applicable tax obligations      |
| Data protection         | POTRAZ requirements and data controller classification |
| Fiscalisation           | Applicable ZIMRA technical requirements                |
| Financial regulation    | RBZ and other relevant regulatory perimeter            |
| Securities regulation   | Applicability of investment-related activities         |
| Insurance regulation    | Applicability of insurance-related activities          |
| Intellectual property   | Vimbai trademark and software rights                   |
| Employment              | Applicable employer and social security obligations    |
| Local operations        | Municipal and other operating requirements             |
| Consumer protection     | Subscription and digital product obligations           |
| International expansion | Cross-border software supply requirements              |

Actual licence requirements, fees, exemptions, statutory references and approval status must be verified against current official sources before these records are approved.

### PART XIII — NORMATIVE REGULATORY CONTRACT

### 65\. Mandatory architectural invariants

The `REGULATORY-CONTRACT.md` shall establish the following non-negotiable guarantees.

Authority: No fabricated licences, unsupported legal permissions, unreviewed legal interpretations or unauthorized transfer of permissions between legal entities.

Extensibility: No hardcoded country-specific business logic. Adding countries, jurisdictions, products, books, operating entities or deployment models shall not require rewriting the regulatory architecture.

Financial integrity: No duplication of Ledger Core, monetary arithmetic, accounting treatment, financial persistence or transaction processing.

Security: No unsigned authorization activation, unauthorized policy rollback, arbitrary executable regulatory policies or unrestricted disclosure of confidential regulatory evidence.

Historical correctness: No destructive rewriting of regulatory history. All material requirements, determinations and authorization changes shall remain traceable.

Customer protection: No unnecessary restriction of unrelated lawful functionality. Customer records shall remain accessible and portable wherever legally permissible.

Institutional continuity: No dependence on one individual, regulatory authority, infrastructure provider, cryptographic algorithm or document format.

Non-duplication: No parallel compliance, taxation, security, workflow, identity, jurisdiction, reporting, automation, intelligence or runtime engines.

Legal oversight: Automated processing shall support legal assessment and enforcement, not replace qualified legal interpretation.

### 66\. Final architectural guarantees

| Property                                | Required target                  |
| --------------------------------------- | -------------------------------- |
| Worldwide regulatory coverage           | Yes                              |
| National and subnational jurisdictions  | Yes                              |
| Multiple operating entities             | Yes                              |
| Unlimited architectural extensibility   | Yes, subject to actual resources |
| Configuration-driven operation          | Yes                              |
| Effective-dated regulatory requirements | Yes                              |
| Historical reproducibility              | Yes                              |
| Feature-level authorization             | Yes                              |
| Licence lifecycle management            | Yes                              |
| Registration lifecycle management       | Yes                              |
| Certification lifecycle management      | Yes                              |
| Regulatory conflict management          | Yes                              |
| Regulatory threshold management         | Yes                              |
| Regulatory intelligence                 | Yes                              |
| Regulatory simulation                   | Yes                              |
| Regulatory traceability                 | Yes                              |
| Independent verification                | Yes                              |
| Offline-first compatibility             | Yes                              |
| Sovereign deployment compatibility      | Yes                              |
| Self-hosting compatibility              | Yes                              |
| Distributed deployment compatibility    | Yes                              |
| Regulatory resilience                   | Yes                              |
| Long-term preservation                  | Yes                              |
| Privacy preservation                    | Yes                              |
| Cryptographic agility                   | Yes                              |
| Human legal oversight                   | Yes                              |
| Non-custodial business boundaries       | Yes                              |
| Ledger Core independence                | Yes                              |
| Duplicate processing engines            | No                               |
| Fabricated regulatory authorization     | No                               |
| Target engineering readiness            | D4                               |
| Target regulatory readiness             | R5                               |

### 67\. Final design determination

`Vimbai/regulatory/` shall become Vimbai's authoritative corporate regulatory configuration, governance and authorization component.

It shall define what Vimbai is legally permitted, required, restricted and prohibited from doing across the world.

The existing Rust components shall perform the operational processing and enforcement of those approved requirements.

Vimbai should ultimately be capable of entering a new jurisdiction by introducing its regulatory package, obtaining applicable authorizations, verifying the necessary controls and publishing approved configurations, rather than redesigning the entire system.

Repository verification and delivery status: I inspected the actual repository at commit `a8b5ac33941a5a008718c45c6771f0d78de503d3`, including relevant directory listings, the existing `regulation.rs` source and selected sections of the related design documents. This is a proposed comprehensive design, not an implemented or independently certified regulatory system. I have not audited every source file, verified the laws of all 195 countries, created the individual design files, or modified the repository. Overlapping directories from our earlier discussions have been retained as canonical components or reference views to prevent duplicated authority.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [regulatory/STRUCTURE.md:13](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/regulatory/STRUCTURE.md#L13).

Observed source: The pinned architecture distinguishes the corporation's regulatory obligations from its customers' obligations and refers to existing component owners.

Required boundary: A structural reference must identify the corporate obligation owner and cited source edition, keeping customer-side obligations as separate owner references. Inventory layout cannot create an authority decision or determine the law of a jurisdiction.

**File-specific proposed acceptance (NotRun):** A fictional corporate reporting requirement and customer reporting requirement share a display title but have distinct owner identifiers. An inventory view retains both without combining obligations or declaring either applicable; no data mutation or filing. NotRun.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns canonical regulatory artifact placement.

## Does not own

This file does not own effects or source facts outside this lane; a computed or UI status cannot grant regulatory authority, file a return, settle funds or post a journal.

## Invariants

Revision 60 source observation at 2187ba166dcc (blob ed5c6c2de0f7c4ef47f0ea2712bdcf92cca850e2): The area documents its structure separately from authority.
Proposed qualified behavior: Do not infer licence/register state from planned directories or filenames; exact scoped source and signed policy revision are required.

## Integration

```text
authorized tax scope, rule or receipt evidence
   ↓
canonical regulatory artifact placement
   ↓
qualified determination, filing or Accounting consumers
```

## Scalability

No semantic limit is imposed on tax profiles, eligible periods or historical editions. Use explicit budgets, continuation and no silent truncation.

## Determinism

Pin version, unit, policy, effective dates and stable ordering.

## Resource safety

Use Safe Rust, bounded reads, checked arithmetic and scoped cancellation.

## Errors

Distinguish incomplete, unknown, refused and stale authority.

## Serialization

Encode versioned rule, fact and edition identity, exact units and effective cut, and keep observed, calculated and posted states distinguishable.

## Testing

Proposed acceptance IDs TFX10, TFX14 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---
