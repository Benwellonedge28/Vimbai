**Status:** design specification. It is not evidence that anything described here is implemented.

### VIMBAI IDENTITY

### Comprehensive domain identity, identity verification and identity assurance design specification

Target directory: `rust/crates/domains/identity/`

Vimbai Identity shall become a comprehensive business-domain identity management and verification system capable of establishing who individuals, organisations, institutions, counterparties and other economic participants are, what evidence supports their identities, and whether their identities satisfy applicable verification requirements.

It must support Vimbai's global, offline-first, self-hosted, distributed and federated architecture without requiring every participant to depend on a central identity authority.

Most importantly, Vimbai already has two separate identity crates. Their responsibilities must remain distinct.

### PART I — VERIFIED REPOSITORY ARCHITECTURE

### 1\. Repository inspection

I inspected the actual repository through the Repository Manager.

Verified commit: `67f8ed6d79dd7c72c1a65deb5ca514e8b0ab4f82`

### 1.1 Existing domain identity crate

```text
rust/crates/domains/identity/
├── Cargo.toml
└── src/
    ├── lib.rs
    └── kyc.rs
```

[View the existing domain identity crate](https://github.com/Benwellonedge28/Vimbai/tree/67f8ed6d79dd7c72c1a65deb5ca514e8b0ab4f82/rust/crates/domains/identity).

### 1.2 Existing platform identity crate

The repository separately contains:

```text
rust/crates/platform/identity/
├── Cargo.toml
└── src/
    ├── accounts.rs
    ├── claims.rs
    ├── clock.rs
    ├── crypto.rs
    ├── discovery.rs
    ├── error.rs
    ├── fixtures.rs
    ├── i18n.rs
    ├── idp.rs
    ├── jose.rs
    ├── lib.rs
    ├── mfa.rs
    ├── password.rs
    ├── provider.rs
    ├── recovery.rs
    ├── saml.rs
    ├── session.rs
    ├── store.rs
    ├── tests.rs
    └── totp.rs
```

[View the existing platform identity crate](https://github.com/Benwellonedge28/Vimbai/tree/67f8ed6d79dd7c72c1a65deb5ca514e8b0ab4f82/rust/crates/platform/identity).

This distinction is fundamental. The proposed domain identity expansion must not introduce another authentication, password, session, MFA, SSO or identity-provider engine.

### 2\. Existing package and dependencies

The actual domain identity manifest contains:

```toml
[package]
name = "vimbai_service_identity"
version.workspace = true
edition.workspace = true
license.workspace = true
authors.workspace = true
description = "Identity services: the financial identity a Book knows a person by, and the checks made against it."

[dependencies]
vimbai_common = { path = "../../common" }
vimbai_store = { path = "../../adapters/database" }
serde_json = { workspace = true }
```

The existing package name shall be retained.

Both identity crates already prohibit unsafe Rust.

### 3\. Verified existing implementation

I have now read the complete domain identity manifest, `lib.rs`, `kyc.rs`, including its existing tests, and the platform identity crate's `lib.rs`.

The existing domain identity crate implements four principal operations.

| Function              | Current responsibility                                         |
| --------------------- | -------------------------------------------------------------- |
| create_profile()      | Register a person's financial identity                         |
| get_profile()         | Retrieve a scoped financial identity profile                   |
| verify_profile()      | Record submitted document names and update verification status |
| profile_for_subject() | Retrieve the earliest matching profile for a subject           |

The existing storage record is:

```rust
pub const PROFILE: RecordKind =
    RecordKind::new("FinancialProfile", "OWNS_PROFILE");
```

The existing profile contains:

* Subject identifier and legal name.

* National and tax identifiers.

* Date of birth and address.

* Telephone number and email.

* Employer and annual income.

* Verification status and verification timestamp.

* Risk score and KYC document references.

One particularly important existing architectural decision must be preserved: the subject of an identity profile is not necessarily the person who created the profile or a person who has a Vimbai login account.

A Book can therefore maintain financial identities for people who have never registered with Vimbai.

### 4\. Verified weaknesses

The current implementation contains the following constants:

```rust
pub const DOCUMENTS_TO_VERIFY: usize = 2;
pub const RISK_VERIFIED: i64 = 20;
pub const RISK_UNVERIFIED: i64 = 80;
```

These are not suitable as universal production identity verification rules.

| Existing behaviour                                                          | Required correction                                                           |
| --------------------------------------------------------------------------- | ----------------------------------------------------------------------------- |
| Two document strings automatically verify a profile                         | Verify authenticity, validity, ownership and applicable evidence requirements |
| Duplicate document strings can satisfy the document count                   | Detect duplicate and non-independent evidence                                 |
| Verified profiles receive a fixed risk score of 20                          | Obtain authoritative risk assessments                                         |
| Unverified profiles receive a fixed risk score of 80                        | Distinguish identity uncertainty from actual financial risk                   |
| Newly created profiles receive a risk score of zero                         | Represent unassessed risk explicitly                                          |
| Verification timestamp comes from the request                               | Use authoritative timestamp evidence                                          |
| Creation timestamp comes from the request                                   | Distinguish claimed dates from recorded system dates                          |
| Annual income strings are parsed using f64                                  | Use authoritative exact monetary types                                        |
| Missing or invalid numeric values become zero                               | Preserve missing, invalid and unknown states                                  |
| Subject lookup reads at most 500 records                                    | Use indexed, scoped lookup without arbitrary truncation                       |
| Earliest profile automatically wins                                         | Support explicit identity resolution and versioning                           |
| Verification replaces the previous document list                            | Preserve evidence history                                                     |
| Failed verification can leave a previously verified profile marked verified | Support reassessment, suspension, expiry and revocation                       |
| Identity responses include extensive personal information                   | Enforce field-level disclosure and purpose limitation                         |
| Most profile attributes are accepted as strings                             | Introduce typed attributes and validation                                     |

The existing tests confirm inherited behaviour, including automatic verification from two document names. These tests must be preserved as historical compatibility evidence and supplemented with corrected production conformance tests.

The current KYC implementation must not be treated as sufficient evidence of regulatory-grade identity verification.

### PART II — IDENTITY OWNERSHIP AND ARCHITECTURAL BOUNDARIES

### 5\. Domain identity versus platform identity

Domain Identity

Who is this economic participant?

Financial identities

Legal identities

Organisations

KYC and KYB

Identity evidence

Identity assurance

Identity lifecycle

Identity resolution

Platform Identity

Who is accessing Vimbai?

Login accounts

Passwords

Authentication

MFA and TOTP

Sessions and tokens

SSO and SAML

Account recovery

Identity providers

A person may have a financial identity without having a login account. A login account may also exist without completing financial identity verification.

Authentication, identity verification and authorisation are separate processes.

### 6\. Proposed crate specification

| Property             | Specification                                             |
| -------------------- | --------------------------------------------------------- |
| Package              | vimbai_service_identity                                   |
| Directory            | rust/crates/domains/identity/                             |
| Classification       | Business-domain identity and assurance                    |
| Language             | Safe Rust                                                 |
| Architecture         | Modular, configurable and extensible                      |
| Design target        | D4                                                        |
| Deployment           | Embedded, offline, self-hosted, distributed and federated |
| Identity scope       | Personal, organisational and institutional                |
| Privacy              | Data minimisation and purpose limitation                  |
| Verification         | Evidence-based and policy-driven                          |
| Global applicability | Jurisdiction-neutral core                                 |
| Authentication       | Existing platform identity                                |
| Authorisation        | Existing RBAC, ABAC and security infrastructure           |

### 7\. Non-duplication requirements

Identity shall integrate with the following components without absorbing their responsibilities.

| Component                    | Authoritative responsibility                                       |
| ---------------------------- | ------------------------------------------------------------------ |
| platform/identity            | Authentication, credentials, login accounts, MFA, SSO and sessions |
| platform/access-control/rbac | Role-based access control                                          |
| platform/access-control/abac | Attribute-based access control                                     |
| platform/tenancy             | Tenant and organisational access boundaries                        |
| domains/security             | Zero-trust policies and security decisions                         |
| domains/compliance           | Regulatory requirements and compliance determinations              |
| domains/risk                 | Financial, counterparty and operational risk assessments           |
| domains/ownership            | Authoritative ownership relationships                              |
| domains/equity               | Shareholding and equity instruments                                |
| domains/multimodal           | OCR, document extraction and multimodal processing                 |
| domains/data                 | General data governance and processing                             |
| domains/audit                | Independent audit and assurance engagements                        |
| domains/finance              | Financial planning and affordability                               |
| domains/accounting           | Accounting recognition and financial statements                    |
| kernel/ledger-core           | Financial transaction invariants and ledger integrity              |
| common                       | Shared identifiers, money and foundational types                   |
| Application                  | Cross-domain orchestration                                         |
| Runtime                      | Execution, concurrency and operational recovery                    |
| Database adapters            | Persistence, isolation and durability                              |
| Offline synchronisation      | Replication and synchronisation protocols                          |

These are intended ownership boundaries. Their final contracts must be reconciled against the complete implementations of the respective crates.

Identity shall never create an independent ledger, accounting system, authentication service or general-purpose risk engine.

### PART III — COMPREHENSIVE IDENTITY CAPABILITIES

### 8\. Identity subjects

Vimbai shall support an extensible identity subject model.

| Subject                       | Examples                                       |
| ----------------------------- | ---------------------------------------------- |
| Natural person                | Individual, employee, customer, supplier       |
| Household                     | Family or shared household                     |
| Community                     | Local or internationally distributed community |
| Sole trader                   | Individual conducting business                 |
| Partnership                   | General or limited partnership                 |
| Company                       | Private, public or multinational company       |
| Cooperative                   | Member-owned organisation                      |
| Trust                         | Private, charitable or institutional trust     |
| Foundation                    | Commercial or charitable foundation            |
| Non-profit                    | NGO, charity or association                    |
| Government                    | National, provincial or local authority        |
| Public institution            | Ministry, department or public agency          |
| International organisation    | Intergovernmental or multinational institution |
| Informal economic participant | Unregistered trader or informal enterprise     |
| Other recognised entity       | Configurable jurisdiction-specific entity      |

Vimbai must not assume that every legitimate economic participant has a national identity card, passport, registered company number, permanent address or internet connection.

Identity verification requirements shall depend on the purpose, applicable policies and available lawful evidence.

### 9\. Identity architecture

Individuals, organisations and economic participants

### Vimbai Domain Identity

Identity registration and profiles

Identity attributes and relationships

Evidence and document verification

KYC · KYB · KYT evidence binding

Identity resolution and assurance

Identity lifecycle and privacy

Offline and federated identity

Platform Identity

Security

Compliance

Risk

Ownership

Multimodal

Tenancy

Audit

Authoritative storage and runtime infrastructure

The interactions shall occur through approved contracts and application orchestration, not unrestricted domain-to-domain imports.

### PART IV — COMPREHENSIVE DIRECTORY STRUCTURE

### 10\. Crate root

```text
rust/crates/domains/identity/
├── Cargo.toml
├── AGENTS.md
├── README.md
├── IDENTITY-DESIGN.md
├── CHANGELOG.md
├── contracts/
├── policies/
├── schemas/
├── docs/
├── src/
├── tests/
├── benches/
└── examples/
```

All subsequent structures are proposed expansions of the verified existing crate.

### 11\. Foundation

```text
src/
├── lib.rs
├── error.rs
├── result.rs
│
├── foundation/
│   ├── mod.rs
│   ├── identifiers.rs
│   ├── identity_context.rs
│   ├── identity_scope.rs
│   ├── identity_authority.rs
│   ├── provenance.rs
│   ├── invariants.rs
│   ├── effective_date.rs
│   ├── version.rs
│   ├── uncertainty.rs
│   └── validation.rs
│
├── model/
│   ├── mod.rs
│   ├── subject.rs
│   ├── profile.rs
│   ├── attribute.rs
│   ├── assertion.rs
│   ├── evidence.rs
│   ├── verification.rs
│   ├── assurance.rs
│   ├── relationship.rs
│   ├── disclosure.rs
│   └── status.rs
│
└── contracts/
    ├── mod.rs
    ├── commands.rs
    ├── queries.rs
    ├── repository.rs
    ├── evidence_provider.rs
    ├── verification_provider.rs
    ├── policy_provider.rs
    ├── authority_provider.rs
    ├── disclosure_provider.rs
    └── operation_outcome.rs
```

Shared primitives shall be reused from `vimbai_common`.

Domain-specific identity concepts shall remain within Identity.

### 12\. Subject management

```text
src/subjects/
├── mod.rs
├── subject.rs
├── subject_registry.rs
├── subject_type.rs
├── subject_reference.rs
├── subject_classification.rs
├── subject_status.rs
│
├── natural_person/
│   ├── mod.rs
│   ├── person.rs
│   ├── legal_identity.rs
│   ├── preferred_identity.rs
│   ├── civil_identity.rs
│   ├── nationality.rs
│   ├── residency.rs
│   └── capacity_evidence.rs
│
├── legal_entity/
│   ├── mod.rs
│   ├── entity.rs
│   ├── legal_name.rs
│   ├── legal_form.rs
│   ├── registration.rs
│   ├── incorporation.rs
│   ├── jurisdiction.rs
│   ├── legal_status.rs
│   └── dissolution.rs
│
├── collective/
│   ├── mod.rs
│   ├── household.rs
│   ├── community.rs
│   ├── association.rs
│   ├── cooperative.rs
│   └── informal_group.rs
│
└── institutional/
    ├── mod.rs
    ├── government.rs
    ├── public_institution.rs
    ├── international_organisation.rs
    ├── trust.rs
    ├── foundation.rs
    └── custom_entity.rs
```

New subject categories must be introduced through extensible contracts rather than requiring a complete rewrite of the identity system.

### 13\. Identity profiles

```text
src/profiles/
├── mod.rs
├── profile.rs
├── profile_registry.rs
├── profile_scope.rs
├── profile_version.rs
├── profile_status.rs
├── profile_reference.rs
│
├── registration/
│   ├── mod.rs
│   ├── registration_request.rs
│   ├── subject_registration.rs
│   ├── self_registration.rs
│   ├── third_party_registration.rs
│   ├── duplicate_detection.rs
│   └── registration_evidence.rs
│
├── management/
│   ├── mod.rs
│   ├── profile_creation.rs
│   ├── profile_update.rs
│   ├── profile_correction.rs
│   ├── profile_revision.rs
│   ├── profile_linking.rs
│   └── profile_archival.rs
│
└── views/
    ├── mod.rs
    ├── public_profile.rs
    ├── restricted_profile.rs
    ├── financial_profile.rs
    ├── historical_profile.rs
    └── authorised_projection.rs
```

The existing `FinancialProfile` record shall be migrated through this subsystem.

An identity profile must not automatically grant access to the person or organisation it describes.

### 14\. Identity attributes

```text
src/attributes/
├── mod.rs
├── attribute.rs
├── attribute_definition.rs
├── attribute_registry.rs
├── attribute_value.rs
├── attribute_provenance.rs
├── attribute_validity.rs
├── attribute_verification.rs
├── attribute_history.rs
│
├── names/
│   ├── mod.rs
│   ├── legal_name.rs
│   ├── preferred_name.rs
│   ├── alternative_name.rs
│   ├── former_name.rs
│   ├── name_components.rs
│   └── transliteration_binding.rs
│
├── civil/
│   ├── mod.rs
│   ├── birth_information.rs
│   ├── nationality.rs
│   ├── citizenship.rs
│   └── residency.rs
│
├── contact/
│   ├── mod.rs
│   ├── address.rs
│   ├── telephone.rs
│   ├── email.rs
│   ├── contact_preference.rs
│   └── contact_verification.rs
│
├── economic/
│   ├── mod.rs
│   ├── occupation.rs
│   ├── employment_reference.rs
│   ├── business_activity.rs
│   ├── income_assertion.rs
│   ├── income_evidence.rs
│   └── financial_fact_binding.rs
│
└── organisational/
    ├── mod.rs
    ├── registered_address.rs
    ├── trading_name.rs
    ├── legal_form.rs
    ├── registration_status.rs
    └── business_classification.rs
```

Each attribute shall distinguish:

| Attribute state | Meaning                                        |
| --------------- | ---------------------------------------------- |
| Unknown         | Information is unavailable                     |
| Declared        | Information supplied by a participant          |
| Observed        | Information observed from a source             |
| Corroborated    | Supporting evidence exists                     |
| Verified        | Applicable verification requirements satisfied |
| Disputed        | Conflicting information exists                 |
| Expired         | Supporting validity period ended               |
| Revoked         | Previously accepted assertion withdrawn        |

Identity must not treat a self-declared attribute as an independently verified fact.

### 15\. Identity identifiers

```text
src/identifiers/
├── mod.rs
├── identifier.rs
├── identifier_namespace.rs
├── identifier_scheme.rs
├── identifier_registry.rs
├── identifier_assignment.rs
├── identifier_validation.rs
├── identifier_collision.rs
│
├── personal/
│   ├── mod.rs
│   ├── national_identifier.rs
│   ├── passport_identifier.rs
│   ├── residency_identifier.rs
│   ├── tax_identifier.rs
│   └── alternative_identifier.rs
│
├── organisational/
│   ├── mod.rs
│   ├── company_registration.rs
│   ├── legal_entity_identifier.rs
│   ├── tax_registration.rs
│   ├── charity_registration.rs
│   └── institutional_identifier.rs
│
└── internal/
    ├── mod.rs
    ├── subject_reference.rs
    ├── profile_reference.rs
    ├── external_reference.rs
    └── pseudonymous_reference.rs
```

National identifiers shall not serve as universal database primary keys.

Identity identifiers must include their issuing authority, jurisdiction and namespace where applicable.

A national identifier from one country must not collide with an identical identifier from another country.

### PART V — IDENTITY EVIDENCE AND VERIFICATION

### 16\. Evidence management

```text
src/evidence/
├── mod.rs
├── evidence.rs
├── evidence_registry.rs
├── evidence_reference.rs
├── evidence_type.rs
├── evidence_status.rs
├── evidence_provenance.rs
├── evidence_validity.rs
│
├── collection/
│   ├── mod.rs
│   ├── evidence_request.rs
│   ├── submission.rs
│   ├── submission_context.rs
│   ├── source_binding.rs
│   └── collection_policy.rs
│
├── validation/
│   ├── mod.rs
│   ├── completeness.rs
│   ├── authenticity_binding.rs
│   ├── integrity_binding.rs
│   ├── expiry.rs
│   ├── duplicate_evidence.rs
│   ├── subject_association.rs
│   └── independence.rs
│
├── provenance/
│   ├── mod.rs
│   ├── issuer_reference.rs
│   ├── source_reference.rs
│   ├── acquisition_method.rs
│   ├── acquisition_time.rs
│   ├── custody_binding.rs
│   └── transformation_history.rs
│
└── lifecycle/
    ├── mod.rs
    ├── acceptance.rs
    ├── rejection.rs
    ├── replacement.rs
    ├── expiry.rs
    ├── revocation.rs
    └── retention_binding.rs
```

Evidence shall be referenced through the authoritative document and storage infrastructure.

Identity must not create another general-purpose document storage engine.

### 17\. Identity documents

```text
src/documents/
├── mod.rs
├── identity_document.rs
├── document_type.rs
├── document_registry.rs
├── document_requirements.rs
├── document_reference.rs
│
├── personal/
│   ├── mod.rs
│   ├── passport.rs
│   ├── national_identity.rs
│   ├── driving_licence.rs
│   ├── birth_certificate.rs
│   ├── residence_permit.rs
│   └── alternative_document.rs
│
├── organisational/
│   ├── mod.rs
│   ├── incorporation_certificate.rs
│   ├── registration_certificate.rs
│   ├── constitutional_document.rs
│   ├── tax_certificate.rs
│   ├── operating_licence.rs
│   └── institutional_document.rs
│
├── supporting/
│   ├── mod.rs
│   ├── address_evidence.rs
│   ├── employment_evidence.rs
│   ├── income_evidence.rs
│   ├── representation_evidence.rs
│   └── ownership_evidence_binding.rs
│
└── processing/
    ├── mod.rs
    ├── extraction_binding.rs
    ├── ocr_binding.rs
    ├── multimodal_binding.rs
    ├── extracted_attribute_mapping.rs
    ├── document_consistency.rs
    └── human_review.rs
```

OCR extraction must not automatically establish document authenticity.

An extracted passport number is an observed attribute until the applicable verification process establishes sufficient assurance.

### 18\. Identity verification engine

```text
src/verification/
├── mod.rs
├── verification_request.rs
├── verification_case.rs
├── verification_plan.rs
├── verification_result.rs
├── verification_status.rs
├── verification_context.rs
│
├── requirements/
│   ├── mod.rs
│   ├── requirement.rs
│   ├── requirement_set.rs
│   ├── applicability.rs
│   ├── evidence_requirements.rs
│   ├── alternative_evidence.rs
│   └── policy_resolution.rs
│
├── checks/
│   ├── mod.rs
│   ├── identity_consistency.rs
│   ├── document_validity.rs
│   ├── issuer_verification.rs
│   ├── attribute_verification.rs
│   ├── subject_association.rs
│   ├── address_verification.rs
│   ├── contact_verification.rs
│   ├── registration_verification.rs
│   └── conflicting_evidence.rs
│
├── evaluation/
│   ├── mod.rs
│   ├── evidence_evaluation.rs
│   ├── requirement_evaluation.rs
│   ├── verification_decision.rs
│   ├── decision_explanation.rs
│   ├── uncertainty.rs
│   └── verification_receipt.rs
│
├── review/
│   ├── mod.rs
│   ├── manual_review.rs
│   ├── reviewer_binding.rs
│   ├── additional_evidence.rs
│   ├── exception_review.rs
│   └── independent_review.rs
│
└── lifecycle/
    ├── mod.rs
    ├── initiation.rs
    ├── evidence_collection.rs
    ├── assessment.rs
    ├── completion.rs
    ├── reassessment.rs
    ├── expiry.rs
    └── revocation.rs
```

Verification must evaluate the quality and applicability of evidence, not merely count documents.

### 19\. Verification state machine

A previously verified identity may subsequently expire, become disputed or be revoked.

Historical verification evidence must remain traceable subject to lawful retention requirements.

### 20\. Identity assurance

```text
src/assurance/
├── mod.rs
├── assurance_profile.rs
├── assurance_level.rs
├── assurance_policy.rs
├── assurance_requirement.rs
├── assurance_evaluation.rs
├── assurance_result.rs
│
├── dimensions/
│   ├── mod.rs
│   ├── identity_existence.rs
│   ├── identity_uniqueness.rs
│   ├── attribute_reliability.rs
│   ├── evidence_authenticity.rs
│   ├── subject_association.rs
│   ├── issuer_reliability.rs
│   └── evidence_freshness.rs
│
└── lifecycle/
    ├── mod.rs
    ├── assurance_issuance.rs
    ├── assurance_upgrade.rs
    ├── assurance_downgrade.rs
    ├── assurance_expiry.rs
    └── assurance_revocation.rs
```

Illustrative assurance classifications may include:

| Level | Meaning                                      |
| ----- | -------------------------------------------- |
| A0    | Identity declared                            |
| A1    | Basic supporting evidence                    |
| A2    | Corroborated identity                        |
| A3    | Verified against applicable trusted evidence |
| A4    | Enhanced identity assurance                  |

These are proposed internal classifications, not claims of certification under an external identity standard.

Applicable policies shall define the actual assurance requirements.

Identity assurance must remain separate from authentication assurance and financial risk.

### PART VI — KYC, KYB AND DUE DILIGENCE

### 21\. Know Your Customer — KYC

The existing `kyc.rs` shall evolve into a comprehensive subsystem.

```text
src/kyc/
├── mod.rs
├── case.rs
├── case_registry.rs
├── customer_context.rs
├── customer_classification.rs
├── onboarding_requirements.rs
│
├── identification/
│   ├── mod.rs
│   ├── customer_identity.rs
│   ├── identity_attributes.rs
│   ├── identity_evidence.rs
│   └── identity_verification.rs
│
├── due_diligence/
│   ├── mod.rs
│   ├── simplified.rs
│   ├── standard.rs
│   ├── enhanced.rs
│   ├── purpose_of_relationship.rs
│   ├── expected_activity.rs
│   ├── source_of_funds_evidence.rs
│   ├── source_of_wealth_evidence.rs
│   └── compliance_binding.rs
│
├── assessment/
│   ├── mod.rs
│   ├── assurance_binding.rs
│   ├── risk_binding.rs
│   ├── screening_binding.rs
│   ├── requirement_evaluation.rs
│   └── decision.rs
│
└── lifecycle/
    ├── mod.rs
    ├── onboarding.rs
    ├── periodic_review.rs
    ├── event_driven_review.rs
    ├── remediation.rs
    ├── suspension.rs
    └── closure.rs
```

KYC requirements shall be applicable to the organisation's activities, legal obligations and verification purpose.

Vimbai must not impose banking-grade KYC universally on every individual maintaining a private Book.

### 22\. Know Your Business — KYB

```text
src/kyb/
├── mod.rs
├── business_case.rs
├── business_identity.rs
├── business_classification.rs
│
├── registration/
│   ├── mod.rs
│   ├── registration_evidence.rs
│   ├── incorporation_evidence.rs
│   ├── registry_binding.rs
│   ├── registration_status.rs
│   └── operating_authority.rs
│
├── governance/
│   ├── mod.rs
│   ├── director_reference.rs
│   ├── officer_reference.rs
│   ├── trustee_reference.rs
│   ├── authorised_representative.rs
│   └── authority_evidence.rs
│
├── ownership/
│   ├── mod.rs
│   ├── ownership_binding.rs
│   ├── beneficial_owner_binding.rs
│   ├── controlling_person_binding.rs
│   ├── ownership_evidence.rs
│   └── unresolved_ownership.rs
│
├── assessment/
│   ├── mod.rs
│   ├── business_verification.rs
│   ├── representative_verification.rs
│   ├── ownership_verification_binding.rs
│   ├── compliance_binding.rs
│   └── assurance_result.rs
│
└── lifecycle/
    ├── mod.rs
    ├── onboarding.rs
    ├── registration_change.rs
    ├── ownership_change.rs
    ├── periodic_review.rs
    └── closure.rs
```

The identity of a beneficial owner shall be verified here, while ownership percentages, shareholdings and control relationships remain with the authoritative ownership and equity components.

### 23\. Counterparty identity

```text
src/counterparties/
├── mod.rs
├── counterparty_reference.rs
├── counterparty_identity.rs
├── counterparty_classification.rs
├── customer_identity.rs
├── supplier_identity.rs
├── employee_identity.rs
├── lender_identity.rs
├── borrower_identity.rs
├── investor_identity.rs
├── donor_identity.rs
├── beneficiary_identity.rs
├── institutional_identity.rs
├── relationship_binding.rs
└── assurance_requirements.rs
```

A single person may simultaneously be a customer, supplier, employee and investor without requiring four independent identity engines.

### 24\. Screening and transaction identity bindings

```text
src/screening/
├── mod.rs
├── screening_request.rs
├── subject_mapping.rs
├── sanctions_binding.rs
├── politically_exposed_person_binding.rs
├── adverse_information_binding.rs
├── compliance_result.rs
├── potential_match.rs
├── false_positive_review.rs
├── screening_freshness.rs
└── reassessment.rs

src/transaction_identity/
├── mod.rs
├── participant_reference.rs
├── counterparty_assurance.rs
├── transaction_context.rs
├── identity_evidence_binding.rs
├── transaction_monitoring_binding.rs
├── applicable_requirements.rs
└── identity_eligibility.rs
```

Identity supplies verified subject information to compliance and transaction-monitoring processes.

It must not implement independent sanctions databases, anti-money-laundering monitoring, transaction risk scoring or ledger transaction validation.

### PART VII — IDENTITY RESOLUTION AND RELATIONSHIPS

### 25\. Identity resolution

```text
src/resolution/
├── mod.rs
├── resolution_request.rs
├── resolution_context.rs
├── resolution_result.rs
│
├── matching/
│   ├── mod.rs
│   ├── exact_identifier.rs
│   ├── attribute_matching.rs
│   ├── name_matching_binding.rs
│   ├── contextual_matching.rs
│   ├── candidate_generation.rs
│   ├── confidence.rs
│   └── ambiguity.rs
│
├── deduplication/
│   ├── mod.rs
│   ├── duplicate_candidate.rs
│   ├── duplicate_review.rs
│   ├── false_match.rs
│   └── duplicate_resolution.rs
│
├── linking/
│   ├── mod.rs
│   ├── subject_link.rs
│   ├── profile_link.rs
│   ├── account_link.rs
│   ├── external_identity_link.rs
│   ├── link_evidence.rs
│   └── unlinking.rs
│
└── consolidation/
    ├── mod.rs
    ├── merge_proposal.rs
    ├── merge_validation.rs
    ├── merge_approval.rs
    ├── merge_history.rs
    ├── split_identity.rs
    └── reference_preservation.rs
```

Identity consolidation must be reversible where technically and legally appropriate.

A matching name alone must never cause two identities to be automatically merged.

### 26\. Identity relationships and representation

```text
src/relationships/
├── mod.rs
├── relationship.rs
├── relationship_type.rs
├── relationship_registry.rs
├── relationship_evidence.rs
├── relationship_validity.rs
│
├── personal/
│   ├── mod.rs
│   ├── guardian_reference.rs
│   ├── dependent_reference.rs
│   ├── household_relationship.rs
│   └── authorised_representative.rs
│
├── organisational/
│   ├── mod.rs
│   ├── employee_reference.rs
│   ├── director_reference.rs
│   ├── officer_reference.rs
│   ├── trustee_reference.rs
│   └── membership_binding.rs
│
└── representation/
    ├── mod.rs
    ├── representative_identity.rs
    ├── representation_claim.rs
    ├── authority_document.rs
    ├── authority_scope.rs
    ├── authority_validity.rs
    └── authorisation_binding.rs
```

Being identified as a director, employee, guardian or representative does not automatically grant Vimbai access permissions.

Identity establishes the relationship evidence. Authorisation remains with the applicable security components.

### PART VIII — DIGITAL, SOVEREIGN AND FEDERATED IDENTITY

### 27\. Digital identity credentials

```text
src/credentials/
├── mod.rs
├── identity_credential.rs
├── credential_type.rs
├── credential_schema.rs
├── credential_registry.rs
├── issuer_reference.rs
├── subject_binding.rs
│
├── assertions/
│   ├── mod.rs
│   ├── identity_assertion.rs
│   ├── attribute_assertion.rs
│   ├── verification_assertion.rs
│   ├── assurance_assertion.rs
│   └── assertion_validity.rs
│
├── verifiable/
│   ├── mod.rs
│   ├── credential_binding.rs
│   ├── presentation_binding.rs
│   ├── proof_verification_binding.rs
│   ├── selective_disclosure_binding.rs
│   └── credential_status_binding.rs
│
└── lifecycle/
    ├── mod.rs
    ├── issuance.rs
    ├── presentation.rs
    ├── renewal.rs
    ├── suspension.rs
    ├── expiry.rs
    └── revocation.rs
```

These credentials represent verified business identity attributes.

They are not passwords, access tokens, login credentials or session credentials.

Cryptographic operations shall use authoritative security and cryptographic providers.

### 28\. Identity authorities

```text
src/authorities/
├── mod.rs
├── authority.rs
├── authority_registry.rs
├── authority_namespace.rs
├── authority_classification.rs
├── authority_capabilities.rs
├── authority_trust_binding.rs
│
├── sources/
│   ├── mod.rs
│   ├── civil_registry.rs
│   ├── company_registry.rs
│   ├── tax_authority.rs
│   ├── professional_registry.rs
│   ├── financial_institution.rs
│   ├── institutional_authority.rs
│   └── community_attestation.rs
│
└── verification/
    ├── mod.rs
    ├── authority_validation.rs
    ├── authority_status.rs
    ├── jurisdiction_applicability.rs
    ├── evidence_reliability.rs
    └── authority_revocation.rs
```

Community attestations may support identity establishment where applicable policies permit them, but must not be represented as equivalent to government-issued identity evidence without justification.

### 29\. Federated identity

```text
src/federation/
├── mod.rs
├── federation_context.rs
├── federated_subject.rs
├── federated_profile.rs
├── identity_namespace.rs
├── external_authority.rs
│
├── exchange/
│   ├── mod.rs
│   ├── identity_request.rs
│   ├── identity_response.rs
│   ├── attribute_exchange.rs
│   ├── assurance_exchange.rs
│   ├── evidence_reference_exchange.rs
│   └── disclosure_binding.rs
│
├── trust/
│   ├── mod.rs
│   ├── trust_agreement.rs
│   ├── trust_scope.rs
│   ├── issuer_acceptance.rs
│   ├── assurance_equivalence.rs
│   └── trust_revocation.rs
│
└── reconciliation/
    ├── mod.rs
    ├── external_subject_resolution.rs
    ├── conflicting_assertions.rs
    ├── authority_precedence.rs
    ├── revocation_binding.rs
    └── reconciliation_result.rs
```

Conceptual federated architecture. Independent installations exchange authorised identity assertions without requiring a universal central identity database.

Vimbai shall not require every person in the world to register with one central identity server.

Independent installations shall be able to establish local identities and exchange appropriate verification assertions.

### PART IX — PRIVACY AND IDENTITY SOVEREIGNTY

### 30\. Privacy management

```text
src/privacy/
├── mod.rs
├── privacy_context.rs
├── processing_purpose.rs
├── lawful_basis_binding.rs
├── data_minimisation.rs
├── sensitive_attributes.rs
│
├── disclosure/
│   ├── mod.rs
│   ├── disclosure_request.rs
│   ├── disclosure_policy.rs
│   ├── disclosure_scope.rs
│   ├── field_selection.rs
│   ├── selective_disclosure.rs
│   ├── redaction.rs
│   └── disclosure_receipt.rs
│
├── consent/
│   ├── mod.rs
│   ├── consent_binding.rs
│   ├── consent_scope.rs
│   ├── consent_evidence.rs
│   ├── consent_withdrawal.rs
│   └── processing_reassessment.rs
│
├── rights/
│   ├── mod.rs
│   ├── access_request.rs
│   ├── correction_request.rs
│   ├── portability_request.rs
│   ├── restriction_request.rs
│   └── erasure_request.rs
│
└── retention/
    ├── mod.rs
    ├── retention_policy_binding.rs
    ├── retention_period.rs
    ├── legal_hold_binding.rs
    ├── disposal_binding.rs
    └── anonymisation_binding.rs
```

Identity information shall be disclosed only to the extent necessary for the authorised purpose.

For example, an application may need to establish that a person satisfies an applicable age requirement without receiving their complete date of birth.

### 31\. Biometric identity evidence

```text
src/biometric_evidence/
├── mod.rs
├── biometric_evidence_reference.rs
├── collection_authorisation.rs
├── processing_purpose.rs
├── subject_association_binding.rs
├── liveness_result_binding.rs
├── verification_result_binding.rs
├── alternative_verification.rs
├── retention_binding.rs
└── deletion_binding.rs
```

Identity shall consume authorised biometric verification results where appropriate.

It shall not independently implement facial recognition, fingerprint matching, biometric authentication or biometric model training.

Biometric processing must be purpose-limited, proportionate and subject to applicable legal and privacy requirements. Non-biometric alternatives should be available wherever feasible.

### 32\. Data residency and sovereignty

```text
src/sovereignty/
├── mod.rs
├── identity_authority.rs
├── local_identity_control.rs
├── jurisdiction_binding.rs
├── data_residency_binding.rs
├── cross_border_disclosure.rs
├── portability_binding.rs
├── independent_verification.rs
└── sovereignty_evidence.rs
```

Users and organisations must be able to operate their own identity records without mandatory dependence on Vimbai-managed cloud infrastructure.

Data residency, transfer restrictions and disclosure requirements shall be enforced through the authoritative security, compliance and infrastructure components.

### PART X — CONFIGURABLE IDENTITY POLICIES

### 33\. Policy architecture

```text
src/policies/
├── mod.rs
├── identity_policy.rs
├── policy_registry.rs
├── policy_resolution.rs
├── policy_applicability.rs
├── policy_version.rs
├── policy_validation.rs
│
├── verification/
│   ├── mod.rs
│   ├── verification_requirements.rs
│   ├── evidence_acceptance.rs
│   ├── assurance_requirements.rs
│   ├── alternative_evidence.rs
│   └── reassessment_policy.rs
│
├── jurisdiction/
│   ├── mod.rs
│   ├── jurisdiction_context.rs
│   ├── legal_identity_requirements.rs
│   ├── business_identity_requirements.rs
│   ├── identifier_scheme_binding.rs
│   └── compliance_binding.rs
│
├── organisational/
│   ├── mod.rs
│   ├── onboarding_policy.rs
│   ├── counterparty_policy.rs
│   ├── reviewer_requirements.rs
│   └── approval_requirements.rs
│
└── privacy/
    ├── mod.rs
    ├── collection_policy.rs
    ├── disclosure_policy.rs
    ├── retention_policy.rs
    └── sensitive_attribute_policy.rs
```

No universal document count, verification threshold, identity risk score or national identification format shall be hardcoded.

Policies shall be versioned, effective-dated and validated before activation.

### 34\. International standards interoperability

Identity should support appropriate interoperability with standards and frameworks including:

| Standard or framework            | Intended integration                              |
| -------------------------------- | ------------------------------------------------- |
| W3C Verifiable Credentials       | Portable verified identity assertions             |
| W3C Decentralized Identifiers    | Decentralised identifier interoperability         |
| ISO 17442                        | Legal Entity Identifiers                          |
| ISO 3166                         | Country and jurisdiction references               |
| ICAO Doc 9303                    | Machine-readable travel document interoperability |
| NIST SP 800-63                   | Identity proofing and assurance concepts          |
| FATF recommendations             | Applicable customer due-diligence requirements    |
| GDPR and applicable privacy laws | Identity data protection requirements             |

Support must be implemented through versioned contracts.

Referencing a standard in this design does not establish compliance or certification.

### PART XI — OFFLINE, DISTRIBUTED AND CONCURRENT IDENTITY

### 35\. Offline-first identity

```text
src/offline/
├── mod.rs
├── offline_context.rs
├── local_subject_registration.rs
├── local_profile_management.rs
├── local_evidence_collection.rs
├── cached_authority_evidence.rs
├── offline_verification.rs
├── provisional_assurance.rs
├── stale_verification.rs
├── deferred_verification.rs
├── revocation_freshness.rs
├── synchronisation_binding.rs
└── reconciliation.rs
```

| Capability                                 | Offline operation                        |
| ------------------------------------------ | ---------------------------------------- |
| Create identity profile                    | Supported                                |
| Update declared attributes                 | Supported                                |
| Collect identity evidence                  | Supported                                |
| Review locally available documents         | Supported                                |
| Verify cached signed evidence              | Supported subject to policy              |
| Query live government registry             | Deferred until available                 |
| Confirm current external revocation status | Subject to freshness requirements        |
| Exchange federated identity assertions     | Deferred or locally supported            |
| Complete high-assurance verification       | Only when required evidence is available |

A disconnected device must not falsely claim that it has checked an external authority.

### 36\. Distributed identity

```text
src/distributed/
├── mod.rs
├── distributed_subject_reference.rs
├── identity_authority_scope.rs
├── namespace_resolution.rs
├── distributed_profile_version.rs
├── assertion_consistency.rs
├── concurrent_registration.rs
├── conflicting_identity_claims.rs
├── authority_transfer.rs
├── partition_context.rs
├── revocation_propagation_binding.rs
├── data_locality_binding.rs
└── reconciliation_binding.rs
```

Identity shall support distributed deployments without implementing another consensus, replication or networking engine.

Independent authorities may maintain different identity assertions about the same subject. Conflicts must be represented explicitly and resolved through applicable evidence and policies.

### 37\. Concurrency

```text
src/concurrency/
├── mod.rs
├── operation_version.rs
├── expected_state.rs
├── profile_revision_guard.rs
├── attribute_revision_guard.rs
├── registration_guard.rs
├── evidence_submission_guard.rs
├── verification_transition_guard.rs
├── identity_merge_guard.rs
├── credential_revocation_guard.rs
├── conflict_classification.rs
└── reconciliation_binding.rs
```

| Concurrent operation              | Required guarantee                       |
| --------------------------------- | ---------------------------------------- |
| Simultaneous profile updates      | No silent lost updates                   |
| Repeated registration requests    | Idempotent request handling              |
| Concurrent verification           | Version-consistent evidence              |
| Concurrent evidence replacement   | Preserve applicable history              |
| Simultaneous identity merges      | No corrupted references                  |
| Verification during revocation    | No unauthorised assurance elevation      |
| Distributed identity registration | Explicit namespace and conflict handling |
| Independent organisations         | Isolation                                |

Runtime owns execution concurrency. Database adapters own transaction isolation. Identity defines the business invariants those components must preserve.

### PART XII — SECURITY, RESILIENCE AND RECOVERY

### 38\. Identity security

```text
src/security/
├── mod.rs
├── security_context_binding.rs
├── authenticated_actor_binding.rs
├── subject_actor_distinction.rs
├── organisation_scope.rs
├── book_scope.rs
├── permission_binding.rs
├── verification_authority_binding.rs
├── reviewer_authorisation.rs
├── segregation_of_duties.rs
├── field_level_access.rs
├── sensitive_data_binding.rs
├── encryption_binding.rs
├── disclosure_enforcement.rs
├── export_authorisation.rs
└── security_evidence.rs
```

Identity shall never trust a caller's unsupported assertion that they are an authorised reviewer, government authority, verified subject or administrator.

All such authority must come from authenticated and authorised context.

### 39\. Identity fraud evidence

```text
src/fraud_evidence/
├── mod.rs
├── suspected_impersonation.rs
├── conflicting_identifiers.rs
├── duplicate_document.rs
├── document_manipulation_binding.rs
├── identity_theft_report.rs
├── suspicious_registration.rs
├── compromised_evidence.rs
├── fraud_signal.rs
├── risk_escalation_binding.rs
├── incident_binding.rs
└── remediation.rs
```

Identity may identify inconsistencies and produce fraud-related evidence.

It must not automatically declare a person fraudulent merely because identity information is incomplete, unusual or conflicting.

Authoritative fraud and risk determinations remain with their respective components.

### 40\. Identity disputes and remediation

```text
src/disputes/
├── mod.rs
├── dispute.rs
├── dispute_registry.rs
├── disputed_attribute.rs
├── disputed_identity.rs
├── disputed_verification.rs
├── identity_theft_claim.rs
├── correction_evidence.rs
├── review_binding.rs
├── resolution.rs
├── appeal.rs
└── resolution_history.rs
```

Users shall have appropriate mechanisms to challenge incorrect identity information and verification outcomes.

Corrections must preserve necessary historical references without unnecessarily retaining sensitive personal data.

### 41\. Resilience and recovery

```text
src/recovery/
├── mod.rs
├── interrupted_registration.rs
├── interrupted_verification.rs
├── interrupted_evidence_submission.rs
├── interrupted_identity_merge.rs
├── interrupted_credential_operation.rs
├── uncertain_external_verification.rs
├── incomplete_disclosure.rs
├── recovery_plan.rs
├── reconciliation.rs
└── recovery_verification.rs
```

The crate shall support safe recovery from power loss, process interruption, network failure, storage failure and incomplete external verification.

An interrupted verification must not automatically become successful.

### 42\. Fundamental guarantees

| Guarantee       | Identity requirement                                                           |
| --------------- | ------------------------------------------------------------------------------ |
| Atomicity       | Identity transitions remain internally consistent                              |
| Consistency     | Profiles, evidence and verification states agree                               |
| Isolation       | No unauthorised cross-Book or cross-organisation disclosure                    |
| Durability      | Committed identity records survive interruption                                |
| Traceability    | Verification outcomes reference their supporting evidence                      |
| Determinism     | Identical policy and evidence inputs produce reproducible rule-based decisions |
| Idempotency     | Repeated operations do not duplicate their intended effect                     |
| Recoverability  | Interrupted operations reconcile safely                                        |
| Authenticity    | Assertions distinguish verified and unverified sources                         |
| Confidentiality | Sensitive attributes remain protected                                          |
| Revocability    | Invalidated assertions cease to grant assurance                                |
| Explainability  | Verification decisions identify applicable requirements                        |
| Correctability  | Incorrect identity information can be challenged and corrected                 |
| Portability     | Authorised identity information can be exchanged                               |
| Sovereignty     | Independent installations retain appropriate identity control                  |

Immutability shall apply to required historical decision evidence, not to an unconditional requirement to retain every piece of personal information forever.

### PART XIII — CROSS-DOMAIN INTEGRATION

### 43\. Integration structure

```text
src/integration/
├── mod.rs
│
├── platform_identity/
│   ├── mod.rs
│   ├── account_reference.rs
│   ├── authenticated_actor.rs
│   ├── subject_account_binding.rs
│   └── authentication_evidence.rs
│
├── access_control/
│   ├── mod.rs
│   ├── rbac_binding.rs
│   ├── abac_binding.rs
│   └── authorisation_evidence.rs
│
├── compliance/
│   ├── mod.rs
│   ├── due_diligence_requirements.rs
│   ├── screening_results.rs
│   └── regulatory_evidence.rs
│
├── risk/
│   ├── mod.rs
│   ├── identity_risk_signal.rs
│   ├── counterparty_risk_binding.rs
│   └── risk_assessment_reference.rs
│
├── ownership/
│   ├── mod.rs
│   ├── ownership_reference.rs
│   ├── beneficial_owner_reference.rs
│   └── controlling_person_reference.rs
│
├── multimodal/
│   ├── mod.rs
│   ├── document_extraction.rs
│   ├── extracted_attributes.rs
│   └── verification_evidence.rs
│
├── accounting/
│   ├── mod.rs
│   ├── economic_participant.rs
│   ├── counterparty_reference.rs
│   └── financial_fact_reference.rs
│
└── audit/
    ├── mod.rs
    ├── verification_evidence.rs
    ├── identity_change_evidence.rs
    └── disclosure_evidence.rs
```

These bindings shall consume authoritative capabilities through approved interfaces.

They must not become duplicate implementations.

### 44\. Identity and the ledger

Identity shall provide stable subject references for financial transactions.

For example:

Domain Identity

Establish the participant and relevant identity evidence

Security and Compliance

Determine applicable authorisation and compliance requirements

Application

Coordinate the authorised financial operation

Accounting

Determine the appropriate financial recognition

Ledger Core

Validate and preserve the financial transaction

Identity must not embed unnecessary passport numbers, national identifiers, biometric data or complete identity documents into immutable financial transactions.

Stable references should allow financial records to remain valid even when a participant's name, address or verification status changes.

### PART XIV — CONTINUOUS IDENTITY MANAGEMENT

### 45\. Identity lifecycle

```text
src/lifecycle/
├── mod.rs
├── registration.rs
├── activation.rs
├── profile_revision.rs
├── verification.rs
├── reassessment.rs
├── suspension.rs
├── reactivation.rs
├── expiry.rs
├── revocation.rs
├── archival.rs
├── subject_death_evidence.rs
├── entity_dissolution_evidence.rs
└── closure.rs
```

An identity shall remain historically referentially valid after a person dies or an organisation dissolves.

Its current operational eligibility must be evaluated separately.

### 46\. Continuous identity monitoring

```text
src/monitoring/
├── mod.rs
├── monitoring_requirements.rs
├── evidence_expiry.rs
├── assurance_expiry.rs
├── authority_status_change.rs
├── registration_status_change.rs
├── ownership_change_binding.rs
├── attribute_change.rs
├── conflicting_evidence.rs
├── reassessment_trigger.rs
├── notification_binding.rs
└── resolution.rs
```

Identity shall support event-driven and scheduled reassessment.

Examples include an expired passport, revoked credential, changed company registration status or newly disputed identity attribute.

Runtime and automation shall execute scheduled work.

### 47\. Domain events

```text
src/events/
├── mod.rs
├── identity_event.rs
├── subject_registered.rs
├── profile_created.rs
├── profile_revised.rs
├── attribute_verified.rs
├── evidence_submitted.rs
├── verification_completed.rs
├── verification_rejected.rs
├── assurance_changed.rs
├── identity_disputed.rs
├── identity_merged.rs
├── credential_revoked.rs
├── reassessment_required.rs
├── disclosure_recorded.rs
└── publication_binding.rs
```

Events must contain the minimum identity information required for their authorised purpose.

Sensitive identity documents and personal attributes must not be broadcast indiscriminately.

### PART XV — SCALABILITY AND PERFORMANCE

### 48\. Identity queries and indexing

```text
src/queries/
├── mod.rs
├── subject_lookup.rs
├── profile_lookup.rs
├── identifier_lookup.rs
├── scoped_search.rs
├── attribute_search.rs
├── verification_lookup.rs
├── assurance_lookup.rs
├── historical_lookup.rs
├── relationship_lookup.rs
├── pagination_binding.rs
└── disclosure_projection.rs
```

The existing fixed 500-record subject lookup shall be replaced with an indexed and appropriately scoped query contract.

Search results shall respect field-level access restrictions.

### 49\. Resource-aware workloads

```text
src/workloads/
├── mod.rs
├── workload_descriptor.rs
├── registration_workload.rs
├── bulk_identity_import.rs
├── verification_workload.rs
├── evidence_review_workload.rs
├── resolution_workload.rs
├── reassessment_workload.rs
├── streaming_contract.rs
├── cancellation_contract.rs
└── resource_requirements.rs
```

Identity must scale across the following environments.

| Environment                | Capability                                               |
| -------------------------- | -------------------------------------------------------- |
| Offline smartphone         | Local personal and counterparty identities               |
| Household                  | Shared identity references                               |
| Community                  | Distributed membership identity evidence                 |
| Small business             | Customer and supplier identity management                |
| Enterprise                 | Concurrent identity verification workloads               |
| Government                 | Large-scale authorised institutional identity management |
| International organisation | Multi-jurisdiction identity assurance                    |
| Federated infrastructure   | Independent identity authorities                         |

No arbitrary architectural limit shall restrict the number of identities, profiles, organisations, documents or verification cases.

Resource usage shall remain bounded by configurable runtime and storage budgets.

### 50\. Bulk identity migration

```text
src/import/
├── mod.rs
├── import_request.rs
├── source_mapping.rs
├── subject_mapping.rs
├── attribute_mapping.rs
├── identifier_mapping.rs
├── evidence_mapping.rs
├── duplicate_resolution.rs
├── validation.rs
├── preview.rs
├── import_outcome.rs
└── reconciliation.rs
```

Identity shall support migration from existing financial systems, spreadsheets, paper records and scanned documents.

General-purpose file processing and OCR remain with Data and Multimodal.

Imported identities shall not automatically be classified as verified.

### PART XVI — MACHINE-READABLE CONTRACTS

### 51\. Contract directory

```text
identity/contracts/
├── subject.schema.json
├── identity-profile.schema.json
├── identity-attribute.schema.json
├── identity-identifier.schema.json
├── identity-assertion.schema.json
├── identity-evidence.schema.json
├── identity-document.schema.json
├── identity-authority.schema.json
├── verification-request.schema.json
├── verification-result.schema.json
├── assurance-profile.schema.json
├── assurance-result.schema.json
├── kyc-case.schema.json
├── kyb-case.schema.json
├── counterparty-identity.schema.json
├── identity-relationship.schema.json
├── representation-evidence.schema.json
├── identity-credential.schema.json
├── identity-disclosure.schema.json
├── identity-dispute.schema.json
├── federated-assertion.schema.json
├── identity-operation.schema.json
└── identity-event.schema.json
```

Each contract shall specify scope, version, provenance, applicable validation, state transitions, failure semantics and privacy requirements.

### 52\. Policy assets

```text
identity/policies/
├── schemas/
│   ├── identity-policy.schema.json
│   ├── verification-policy.schema.json
│   ├── assurance-policy.schema.json
│   ├── evidence-policy.schema.json
│   ├── disclosure-policy.schema.json
│   └── retention-policy.schema.json
├── verification/
├── assurance/
├── jurisdiction/
├── organisational/
├── kyc/
├── kyb/
├── federation/
├── privacy/
└── compatibility/
```

Jurisdiction-specific policies shall be maintained as versioned data rather than embedded throughout Rust implementation files.

### PART XVII — EXISTING CODE MIGRATION

### 53\. Migration of `kyc.rs`

| Existing responsibility   | Proposed destination                           |
| ------------------------- | ---------------------------------------------- |
| PROFILE record definition | profiles/ and persistence contracts            |
| create_profile()          | profiles/registration/                         |
| get_profile()             | queries/profile_lookup.rs                      |
| profile_for_subject()     | queries/subject_lookup.rs                      |
| verify_profile()          | verification/ and kyc/                         |
| answer()                  | profiles/views/ and compatibility responses    |
| nullable()                | Typed optional attributes                      |
| number()                  | Exact monetary and typed numeric contracts     |
| documents()               | evidence/ and document references              |
| DOCUMENTS_TO_VERIFY       | Configurable verification requirements         |
| RISK_VERIFIED             | Authoritative risk assessment binding          |
| RISK_UNVERIFIED           | Authoritative risk assessment binding          |
| Existing tests            | Compatibility and corrected conformance suites |

### 54\. Migration subsystem

```text
src/migration/
├── mod.rs
├── legacy_profile.rs
├── legacy_subject_reference.rs
├── legacy_identifier.rs
├── legacy_document_reference.rs
├── legacy_verification_status.rs
├── legacy_risk_score.rs
├── legacy_timestamp.rs
├── legacy_income_value.rs
├── duplicate_profile_resolution.rs
├── historical_verification_evidence.rs
├── migration_validation.rs
└── migration_receipt.rs
```

Previously verified profiles shall retain their historical verification records.

However, verification obtained solely through the existing two-document-count rule must not automatically be elevated into a stronger assurance classification.

Such profiles may require reassessment.

### 55\. Backward compatibility

```text
src/compatibility/
├── mod.rs
├── legacy_kyc_exports.rs
├── legacy_profile_commands.rs
├── legacy_profile_responses.rs
├── legacy_verification_commands.rs
├── legacy_service_routes.rs
├── contract_version.rs
├── deprecation.rs
└── compatibility_validation.rs
```

Existing consumers shall be migrated progressively.

There shall be no separate permanent V2 identity engine.

Compatibility must not preserve insecure verification behaviour as an authoritative production mechanism.

### PART XVIII — TESTING AND VERIFICATION

### 56\. Comprehensive test architecture

```text
identity/tests/
├── conformance/
├── integration/
├── subjects/
├── profiles/
├── attributes/
├── identifiers/
├── evidence/
│   ├── duplicate_evidence.rs
│   ├── evidence_expiry.rs
│   ├── conflicting_evidence.rs
│   └── provenance.rs
├── documents/
├── verification/
│   ├── insufficient_evidence.rs
│   ├── invalid_document.rs
│   ├── duplicate_document.rs
│   ├── forged_assertion.rs
│   ├── verification_expiry.rs
│   ├── verification_revocation.rs
│   └── verification_reassessment.rs
├── assurance/
├── kyc/
├── kyb/
├── counterparties/
├── screening/
├── resolution/
├── relationships/
├── credentials/
├── authorities/
├── federation/
├── privacy/
├── sovereignty/
├── biometric_evidence/
├── disputes/
├── security/
├── concurrency/
├── distributed/
├── offline/
├── recovery/
├── fault_injection/
├── property/
├── migration/
├── compatibility/
└── scale/
```

### 57\. Benchmark structure

```text
identity/benches/
├── subject_registration.rs
├── profile_lookup.rs
├── identifier_lookup.rs
├── attribute_search.rs
├── evidence_validation.rs
├── verification_evaluation.rs
├── identity_resolution.rs
├── duplicate_detection.rs
├── bulk_import.rs
├── federated_resolution.rs
└── concurrent_workloads.rs
```

### 58\. Mandatory acceptance criteria

| Test                                    | Required outcome                    |
| --------------------------------------- | ----------------------------------- |
| Two arbitrary document names submitted  | No automatic verification           |
| Same document submitted twice           | No duplicate assurance contribution |
| Invalid identity document               | Rejected or flagged                 |
| Expired evidence                        | Applicable assurance reassessed     |
| Forged issuer assertion                 | Rejected                            |
| Caller-supplied verification timestamp  | Not accepted as authoritative       |
| Unknown income                          | Remains unknown                     |
| Large monetary income value             | No binary floating-point loss       |
| More than 500 profiles                  | Correct scoped subject lookup       |
| Identical names                         | No automatic identity merge         |
| Cross-jurisdiction identifier collision | Correct namespace isolation         |
| Unauthorised profile request            | Rejected                            |
| Restricted attribute request            | Redacted or rejected                |
| Subject without Vimbai account          | Supported                           |
| Login account without KYC               | Correctly distinguished             |
| Concurrent profile revisions            | No lost update                      |
| Concurrent identity merge               | References remain valid             |
| Network partition                       | No unsupported verification claims  |
| Power interruption                      | Safe recovery                       |
| Revoked identity credential             | No invalid assurance elevation      |
| Historical identity correction          | Financial references remain valid   |
| Bulk import                             | Bounded resource consumption        |
| Legacy verified profile                 | Historical evidence preserved       |
| Safe Rust                               | No unsafe code                      |

### PART XIX — DOCUMENTATION AND IMPLEMENTATION

### 59\. Documentation structure

```text
identity/docs/
├── architecture/
│   ├── overview.md
│   ├── domain-boundaries.md
│   ├── subject-model.md
│   ├── identity-authority-model.md
│   ├── evidence-model.md
│   ├── verification-model.md
│   ├── assurance-model.md
│   ├── privacy-model.md
│   ├── concurrency-model.md
│   ├── federation-model.md
│   └── security-model.md
├── subsystems/
├── contracts/
├── files/
├── policies/
├── migration/
├── operations/
└── verification/
```

Every implementation file shall have an independent design contract containing:

```text
PURPOSE
STATUS
SCOPE
RESPONSIBILITIES
NON_RESPONSIBILITIES
DEPENDENCIES
PUBLIC_CONTRACT
INPUTS
OUTPUTS
STATE_MODEL
IDENTITY_INVARIANTS
PRIVACY_REQUIREMENTS
SECURITY_REQUIREMENTS
CONCURRENCY
RESOURCE_REQUIREMENTS
FAILURE_SEMANTICS
RECOVERY
COMPATIBILITY
IMPLEMENTATION_REQUIREMENTS
VERIFICATION_REQUIREMENTS
FREEZE_CRITERIA
```

The final documentation format must conform to the applicable repository governance requirements.

### 60\. Implementation sequence

* Repository reconciliation — Inspect existing consumers, storage contracts, governance documents and neighbouring identity-related designs.

* Foundation — Establish typed subjects, profiles, identifiers, attributes and evidence contracts.

* Existing KYC correction — Remove document-count verification, fixed risk scores, unsupported timestamps and lossy monetary parsing.

* Identity management — Implement profile lifecycle, scoped queries and historical revisions.

* Evidence and verification — Implement configurable evidence requirements and authoritative verification.

* Identity assurance — Establish versioned assurance and reassessment contracts.

* KYC and KYB — Expand personal and organisational identity due diligence.

* Identity resolution — Implement safe linking, duplicate resolution and reversible consolidation.

* Privacy and security — Implement purpose-limited disclosure, correction, retention and access bindings.

* Digital credentials — Integrate portable identity assertions and trusted authorities.

* Offline and federation — Support independent identity authorities and disconnected operation.

* Concurrency and resilience — Verify conflict handling, interruption recovery and workload isolation.

* Migration and production assurance — Preserve existing records and verify end-to-end behaviour.

Implementation shall deliver complete working capabilities rather than empty modules or placeholders.

### PART XX — CONSOLIDATED TARGET ARCHITECTURE

### 61\. Complete crate overview

```text
rust/crates/domains/identity/
├── Cargo.toml
├── AGENTS.md
├── README.md
├── IDENTITY-DESIGN.md
├── CHANGELOG.md
├── contracts/
├── policies/
├── schemas/
├── docs/
├── src/
│   ├── lib.rs
│   ├── error.rs
│   ├── result.rs
│   ├── foundation/
│   ├── model/
│   ├── contracts/
│   ├── subjects/
│   ├── profiles/
│   ├── attributes/
│   ├── identifiers/
│   ├── evidence/
│   ├── documents/
│   ├── verification/
│   ├── assurance/
│   ├── kyc/
│   ├── kyb/
│   ├── counterparties/
│   ├── screening/
│   ├── transaction_identity/
│   ├── resolution/
│   ├── relationships/
│   ├── credentials/
│   ├── authorities/
│   ├── federation/
│   ├── privacy/
│   ├── biometric_evidence/
│   ├── sovereignty/
│   ├── policies/
│   ├── offline/
│   ├── distributed/
│   ├── concurrency/
│   ├── security/
│   ├── fraud_evidence/
│   ├── disputes/
│   ├── recovery/
│   ├── integration/
│   ├── lifecycle/
│   ├── monitoring/
│   ├── events/
│   ├── queries/
│   ├── workloads/
│   ├── import/
│   ├── migration/
│   └── compatibility/
├── tests/
├── benches/
└── examples/
```

### 62\. Ultimate characteristics

Globally applicable

Jurisdiction-neutral

Sovereign

Privacy-first

Offline-first

Self-hostable

Federated

Distributed

Concurrent

Resilient

Recoverable

Evidence-based

Explainable

Configurable

Extensible

Auditable

Interoperable

Historically traceable

Multi-authority

Multi-organisation

Multi-jurisdiction

Resource-aware

Database-neutral

Intelligent without AI

Secure by design

Zero-trust integrated

Ledger-compatible

Backward-compatible

Safe Rust

Long-term maintainable

These are target architectural requirements, not verified implementation achievements.

### 63\. D4 design freeze requirements

Before implementation readiness can be certified, Identity must have:

* Complete repository and consumer reconciliation.

* Verified non-duplication boundaries.

* Independent per-file design contracts.

* Machine-readable schemas.

* Explicit identity and verification state machines.

* Privacy and security threat models.

* Concurrency and recovery invariants.

* Historical migration contracts.

* Configurable verification and assurance policies.

* Measurable acceptance and performance criteria.

### 64\. Final repository assessment

| Item                                 | Status          |
| ------------------------------------ | --------------- |
| Domain identity crate                | Verified        |
| Platform identity crate              | Verified        |
| Domain identity manifest             | Fully inspected |
| Domain identity lib.rs               | Fully inspected |
| Domain identity kyc.rs               | Fully inspected |
| Existing KYC tests                   | Read            |
| Platform identity inventory          | Verified        |
| Existing verification weaknesses     | Identified      |
| Expanded identity architecture       | Specified       |
| KYC and KYB expansion                | Specified       |
| Sovereign identity                   | Specified       |
| Concurrency and distributed identity | Specified       |
| Privacy and resilience               | Specified       |
| Complete cross-crate reconciliation  | Outstanding     |
| Per-file design contracts            | Outstanding     |
| Implementation                       | Not performed   |
| Compilation and testing              | Not performed   |
| D4 certification                     | Outstanding     |

### 65\. Final architectural direction

Vimbai should maintain three distinct identity concepts.

| Concept                                               | Responsible component   |
| ----------------------------------------------------- | ----------------------- |
| Who is this person or organisation?                   | Domain Identity         |
| Can this actor prove control of their Vimbai account? | Platform Identity       |
| What is this actor permitted to do?                   | RBAC, ABAC and Security |

The ledger shall consume appropriate authorised participant references without becoming an identity management system.

This separation allows Vimbai to serve an individual using an offline smartphone, an informal trader without formal registration, a multinational company or a sovereign government using independently hosted infrastructure.

Vimbai Identity should establish trust through verifiable evidence, not through compulsory central registration.



## TRUST design upgrade: implementation handoff

Keep the expanded Domain Identity master authoritative for its own requirements and reconcile both document lineages before consolidation. Preserve original and eligible aliases without broadening access.

See [repository adoption and verification](../../../../review/BATCH-118-REPOSITORY-ADOPTION.md). The existing design above is retained verbatim. These additions are proposed requirements, not runtime evidence or blanket supersession.


---

## Candidate 106: source-anchored implementation readiness

# Ownership

This file owns historical domain identity design reconciliation.

# Does not own

This file does not own independent authority decisions or unrelated financial effects.

# Invariants

Observed pinned source `rust/crates/domains/identity/src/lib.rs:9` (`pub mod kyc;`): This domain identity library declares a local financial profile module separate from platform identity implementation.

Pinned source rust/crates/domains/identity/IDENTITY-DESIGN.md (blob 86403a57154de6372967cc4b16ca9b8410af8ca9): The original domain Identity design is still present beside its newer refinement. Both are preserved in-place.

Required behavior: Treat the planned credential-oriented sections as economic evidence, preserving source wording/history and using Platform Identity for authentication.

Reconciliation rule: The financial profile record retains its own source edition and cannot substitute for independently supplied platform identity or Book authorization outcome.

# Integration

```text
authorised owner request
   ↓
historical domain identity design reconciliation
   ↓
authorised evidence consumer
```

# Scalability

No semantic limit is imposed on qualified identities, grants, assertions or retained revisions. Page by stable scope and enforce explicit memory and work budgets.

# Determinism

Freeze scope, evidence cut, versions, owner evidence and stable ordering. Use exact amounts and versioned rounding or conversion policy.

# Resource safety

Safe Rust only. Use checked resources and bounded pages. Cancellation must preserve prior authoritative effects and their receipts.

# Errors

Distinguish validation, unauthorized scope, conflict, insufficient capacity, unsupported and unknown outcome. Do not expose protected details or infer success from missing evidence.

# Serialization

Version persisted or exchanged evidence. Bind scope, principal/subject identity, evidence type, revision and original operation reference. Do not serialize credentials; transient state has no independent wire format.

# Testing

File-specific proposed acceptance (NotRun): Synthetic profile P and access decision D both reference subject S; preserve distinct record classes and actual supplied deny status.

IA74-04 (NotRun): An economic representative is verified but has no Book permission. Expected: The relationship is recorded; protected operations still require current Tenancy, Access Control and Security evidence. IA74-05 (NotRun): A profile marked verified by legacy document threshold is migrated without primary verification evidence. Expected: Retain historical status and source but don't upgrade assurance. Missing evidence remains explicit.


---

[Original pinned companion retained verbatim above.]

### Revision 74: Identity and permission qualification

Pinned source rust/crates/domains/identity/IDENTITY-DESIGN.md (blob 86403a57154de6372967cc4b16ca9b8410af8ca9): The original domain Identity design is still present beside its newer refinement. Both are preserved in-place.

Proposed: Treat the planned credential-oriented sections as economic evidence, preserving source wording/history and using Platform Identity for authentication.

Acceptance: IA74-04 (NotRun): An economic representative is verified but has no Book permission. Expected: The relationship is recorded; protected operations still require current Tenancy, Access Control and Security evidence. IA74-05 (NotRun): A profile marked verified by legacy document threshold is migrated without primary verification evidence. Expected: Retain historical status and source but don't upgrade assurance. Missing evidence remains explicit.
