Worked for 1m 11s

### VIMBAI DOMAIN IDENTITY

### Comprehensive reconciled design specification

Target: `rust/crates/domains/identity/IDENTITY-DESIGN.md`

Package: `vimbai_service_identity`

Target readiness: D4

This specification is intended to revise the existing `IDENTITY-DESIGN.md`, not establish a competing identity architecture.

It preserves the economic identity, legal identity, KYC, KYB, verification, assurance and identity lifecycle capabilities already specified in the existing design, while correcting overlapping responsibilities identified during our ownership audit.

The governing principle is that domain identity establishes who an economic participant is, platform identity establishes who is operating Vimbai, and neither independently determines whether a protected financial operation may proceed.

### PART I — VERIFIED REPOSITORY BASELINE

### 1\. Repository inspection

The repository has been inspected at the following commit:

`09aa27e603fde01f3b5aaa535387659d6826ce2e`

The existing identity design contains 65 numbered sections and 70,623 characters. Its complete character range was retrieved during our preceding ownership audit.

I have additionally rechecked the workspace manifest, domain identity manifest, domain identity library entry point and platform identity library entry point.

[Existing IDENTITY-DESIGN.md](https://github.com/Benwellonedge28/Vimbai/blob/09aa27e603fde01f3b5aaa535387659d6826ce2e/rust/crates/domains/identity/IDENTITY-DESIGN.md?utm_source=chatgpt.com)

### 1.1 Existing structure

```text
rust/crates/domains/identity/
├── Cargo.toml
├── IDENTITY-DESIGN.md
└── src/
    ├── lib.rs
    └── kyc.rs
```

### 1.2 Existing package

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

The existing package name shall be preserved.

### 1.3 Existing library entry point

The actual `lib.rs` prohibits unsafe Rust and exposes the existing `kyc` module.

```rust
#![forbid(unsafe_code)]

pub mod kyc;
```

The expanded architecture shall preserve existing consumers through controlled compatibility interfaces.

### 1.4 Security implementation status

You have confirmed that the files specified in `SECURITY_CONTRACT.md` exist in your local implementation.

The Repository Manager reports that `rust/crates/domains/security/SECURITY_CONTRACT.md` is not present at the inspected GitHub commit.

Therefore:

* Existing local security functionality must be reused.

* No competing security implementation shall be introduced.

* Exact security interfaces remain subject to reconciliation when the local contract becomes accessible.

* Missing GitHub files must not be interpreted as proof that the functionality has not been implemented locally.

### 1.5 Other architectural dependencies

The inspected workspace already registers platform identity, tenancy, documents, RBAC, ABAC, offline-sync, compliance, security, accounting, multimodal, ledger-core and ledger-services.

The proposed Books, Risk and Ownership crates are not registered as independent workspace members at this commit. Their intended responsibilities may be specified as integration boundaries, but their APIs must not be invented or treated as available implementations.

### PART II — PURPOSE AND ARCHITECTURAL OWNERSHIP

### 2\. Purpose

Vimbai Domain Identity shall provide universal economic participant identity management and evidence-based identity verification.

It shall support natural persons, legal persons, informal economic participants, households, communities, businesses, institutions, governments and international organisations.

It shall operate across:

* Offline mobile devices.

* Personal computers.

* Local organisational installations.

* Self-hosted infrastructure.

* Distributed enterprise installations.

* Federated international deployments.

A participant shall not be required to create a Vimbai authentication account merely to be represented in a financial or economic record.

### 3\. Identity separation

Platform identity

Authentication identity

Accounts, credentials, sessions, MFA, SSO and authentication providers.

Domain identity

Economic identity

Participants, legal attributes, identity evidence, verification and assurance.

Optional authorised association

Neither identity is a substitute for the other.

Application orchestration

Tenancy, access-control, security and applicable business domains

### 4\. Authoritative responsibilities

| Responsibility                             | Authoritative owner           |
| ------------------------------------------ | ----------------------------- |
| Economic participant identity              | Domain identity               |
| Legal identity attributes                  | Domain identity               |
| External identity identifiers              | Domain identity               |
| Financial identity declarations            | Domain identity               |
| Identity evidence association              | Domain identity               |
| Identity verification and assurance        | Domain identity               |
| KYC/KYB identity assessment                | Domain identity               |
| Authentication accounts                    | Platform identity             |
| Passwords, passkeys and MFA                | Platform identity             |
| Authentication federation                  | Platform identity             |
| Role and permission resolution             | Access-control                |
| Organisational membership                  | Tenancy                       |
| Security policies and protective decisions | Security                      |
| Regulatory obligations and screening       | Compliance                    |
| Documentary content and lifecycle          | Documents                     |
| OCR and multimodal processing              | Multimodal                    |
| Shareholding and equity calculations       | Equity                        |
| General financial risk assessment          | Authoritative risk component  |
| Accounting recognition                     | Accounting                    |
| Financial postings and ledger integrity    | Ledger-core                   |
| Ledger service operations                  | Ledger-services               |
| Book lifecycle and encrypted containers    | Proposed Books infrastructure |
| Database persistence and isolation         | Database adapters             |
| Synchronisation transport                  | Offline-sync                  |
| Event distribution                         | Platform events               |
| Workflow execution                         | Workflow                      |
| Cross-component orchestration              | Application                   |

Domain identity must not introduce independent implementations of any externally owned responsibility.

### 5\. Fundamental guarantees

| Guarantee      | Requirement                                                           |
| -------------- | --------------------------------------------------------------------- |
| Correctness    | Identity claims accurately represent their evidence                   |
| Atomicity      | Related identity state changes commit consistently                    |
| Consistency    | Identity invariants remain satisfied                                  |
| Isolation      | Identity information remains within authorised boundaries             |
| Durability     | Accepted changes survive supported failures                           |
| Traceability   | Claims and verification outcomes retain provenance                    |
| Determinism    | Identical evidence and policy inputs produce reproducible assessments |
| Idempotency    | Repeated requests do not create unintended duplicate records          |
| Recoverability | Interrupted identity operations can be reconciled                     |
| Privacy        | Only necessary identity information is collected and disclosed        |
| Extensibility  | New identity schemes require no architectural rewrite                 |
| Sovereignty    | No mandatory global Vimbai identity database                          |
| Compatibility  | Historical identities remain referentially valid                      |
| Uncertainty    | Missing or unverified facts are never fabricated                      |

Immutability applies to required historical evidence and decision records, subject to lawful retention and disposal requirements. It does not mean that personal information must be retained forever.

### PART III — COMPLETE EXPANDED DIRECTORY STRUCTURE

### 6\. Crate root

```text
rust/crates/domains/identity/
├── AGENTS.md
├── Cargo.toml
├── README.md
├── IDENTITY-DESIGN.md
├── IDENTITY-CONTRACT.md
├── CHANGELOG.md
│
├── src/
│   ├── lib.rs
│   ├── kyc.rs
│   ├── error.rs
│   ├── result.rs
│   │
│   ├── foundation/
│   ├── contracts/
│   ├── subjects/
│   ├── profiles/
│   ├── attributes/
│   ├── identifiers/
│   ├── evidence/
│   ├── verification/
│   ├── assurance/
│   ├── customer_identity/
│   ├── business_identity/
│   ├── counterparties/
│   ├── resolution/
│   ├── relationships/
│   ├── identity_attestations/
│   ├── authorities/
│   ├── identity_exchange/
│   ├── privacy/
│   ├── policies/
│   ├── offline/
│   ├── disputes/
│   ├── lifecycle/
│   ├── integration/
│   ├── events/
│   ├── queries/
│   ├── workloads/
│   ├── import/
│   ├── migration/
│   └── compatibility/
│
├── contracts/
├── policies/
├── docs/
├── tests/
├── benches/
├── fixtures/
└── examples/
```

The names `customer_identity/` and `business_identity/` distinguish the new internal subsystems while preserving the existing `kyc.rs` compatibility module. Rust must not declare competing `kyc.rs` and `kyc/mod.rs` implementations for the same module.

All new directories below are proposed expansions, not claims that these files currently exist.

### 7\. Foundation

```text
src/foundation/
├── mod.rs
├── subject_id.rs
├── profile_id.rs
├── evidence_id.rs
├── verification_id.rs
├── attestation_id.rs
├── identity_context.rs
├── identity_scope.rs
├── provenance.rs
├── effective_date.rs
├── version.rs
├── uncertainty.rs
├── invariants.rs
└── validation.rs
```

The foundation shall contain identity-specific concepts only.

Shared identifiers, exact monetary values, dates, clocks, hashing and serialization primitives shall be reused from approved foundational components.

The crate must not establish another general-purpose `common` implementation.

### 8\. Contracts

```text
src/contracts/
├── mod.rs
├── commands.rs
├── queries.rs
├── repository.rs
├── evidence_provider.rs
├── verification_provider.rs
├── authority_provider.rs
├── policy_requirements.rs
├── assessment_result.rs
├── operation_context.rs
├── transaction_requirements.rs
├── event_contract.rs
├── snapshot_contract.rs
├── portability_contract.rs
└── compatibility.rs
```

These contracts shall define identity-specific operations and the authoritative information required from other components.

They shall not duplicate existing persistence, security or application interfaces.

Any new interface must be justified by an actual missing contract.

### PART IV — UNIVERSAL ECONOMIC PARTICIPANTS

### 9\. Subjects

```text
src/subjects/
├── mod.rs
├── subject.rs
├── subject_type.rs
├── subject_reference.rs
├── subject_registry.rs
├── subject_classification.rs
├── subject_status.rs
├── validation.rs
│
├── natural_person/
│   ├── mod.rs
│   ├── person.rs
│   ├── civil_identity.rs
│   ├── legal_identity.rs
│   ├── preferred_identity.rs
│   └── attribute_references.rs
│
├── legal_entity/
│   ├── mod.rs
│   ├── entity.rs
│   ├── legal_form.rs
│   ├── registration.rs
│   ├── incorporation.rs
│   ├── jurisdiction.rs
│   ├── legal_status.rs
│   └── attribute_references.rs
│
├── collective/
│   ├── mod.rs
│   ├── collective_identity.rs
│   ├── household_reference.rs
│   ├── community_reference.rs
│   ├── association_reference.rs
│   └── cooperative_reference.rs
│
└── institutional/
    ├── mod.rs
    ├── institutional_identity.rs
    ├── government_reference.rs
    ├── public_authority_reference.rs
    └── international_entity_reference.rs
```

The subject registry shall support extensible identity categories.

| Subject category           | Examples                                  |
| -------------------------- | ----------------------------------------- |
| Natural person             | Individual, customer, employee            |
| Informal participant       | Unregistered trader                       |
| Sole trader                | Individual conducting business            |
| Household                  | Family or shared household                |
| Community                  | Local or international community          |
| Partnership                | General or limited partnership            |
| Company                    | Private, public or multinational          |
| Cooperative                | Member-owned organisation                 |
| Trust                      | Private or institutional trust            |
| Estate                     | Deceased person's estate                  |
| Foundation                 | Charitable or other recognised foundation |
| Nonprofit                  | NGO, charity, association                 |
| Government                 | National or local authority               |
| Institution                | Ministry, agency, university              |
| International organisation | Intergovernmental institution             |
| Custom entity              | Configurable recognised subject           |

A subject category shall not automatically establish legal personality, ownership, membership or operational permissions.

### 10\. Profiles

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
│   ├── self_registration.rs
│   ├── third_party_registration.rs
│   ├── registration_validation.rs
│   └── registration_result.rs
│
├── management/
│   ├── mod.rs
│   ├── profile_creation.rs
│   ├── profile_update.rs
│   ├── profile_correction.rs
│   ├── profile_revision.rs
│   └── profile_retirement.rs
│
└── views/
    ├── mod.rs
    ├── legal_profile.rs
    ├── financial_profile.rs
    ├── economic_profile.rs
    ├── institutional_profile.rs
    ├── historical_profile.rs
    └── authorised_projection.rs
```

The existing `FinancialProfile` record shall be migrated into the expanded profile architecture without destroying historical references.

Profiles shall distinguish the subject being described from the authenticated actor performing an operation.

A person may have different authorised identity profiles in different Books without those Books automatically sharing information.

### 11\. Attributes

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
│   └── name_components.rs
│
├── civil/
│   ├── mod.rs
│   ├── birth_information.rs
│   ├── citizenship.rs
│   ├── nationality.rs
│   ├── residency.rs
│   └── civil_status.rs
│
├── contact/
│   ├── mod.rs
│   ├── address.rs
│   ├── telephone.rs
│   ├── email.rs
│   ├── contact_validity.rs
│   └── contact_preference.rs
│
├── economic/
│   ├── mod.rs
│   ├── occupation.rs
│   ├── employment_reference.rs
│   ├── business_activity.rs
│   ├── income_assertion.rs
│   ├── income_evidence.rs
│   ├── source_of_funds_assertion.rs
│   ├── source_of_wealth_assertion.rs
│   └── financial_relationship_reference.rs
│
└── organisational/
    ├── mod.rs
    ├── registered_name.rs
    ├── trading_name.rs
    ├── registered_address.rs
    ├── incorporation_attributes.rs
    ├── legal_form_reference.rs
    └── registration_attributes.rs
```

Each attribute shall distinguish its value, source, validity, verification status and effective date.

The same attribute must not be independently defined in several modules.

For example, nationality shall have one authoritative representation, referenced by subjects and profiles.

Income declarations shall use the authoritative exact monetary representation. Domain identity shall not calculate income statements, net worth, account balances or financial performance.

### 12\. Identifiers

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
├── issuing_authority.rs
├── normalization.rs
├── validity.rs
│
├── personal/
│   ├── mod.rs
│   ├── national_identifier.rs
│   ├── passport_identifier.rs
│   ├── residency_identifier.rs
│   ├── tax_identifier.rs
│   └── professional_identifier.rs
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
    └── external_reference_mapping.rs
```

Identifier schemes shall be jurisdiction-aware, extensible and versioned.

National identity numbers must never become universal database primary keys.

Identifiers from different issuers or namespaces must not collide merely because their textual values match.

### PART V — IDENTITY EVIDENCE

### 13\. Evidence architecture

```text
src/evidence/
├── mod.rs
├── evidence.rs
├── evidence_registry.rs
├── evidence_reference.rs
├── evidence_type.rs
├── evidence_status.rs
├── evidence_validity.rs
│
├── collection/
│   ├── mod.rs
│   ├── evidence_request.rs
│   ├── submission.rs
│   ├── submission_context.rs
│   ├── source_binding.rs
│   └── subject_binding.rs
│
├── documents/
│   ├── mod.rs
│   ├── document_reference.rs
│   ├── document_revision_reference.rs
│   ├── identity_evidence_binding.rs
│   ├── document_requirements.rs
│   ├── subject_association.rs
│   ├── validity_binding.rs
│   ├── authenticity_binding.rs
│   └── extraction_result_binding.rs
│
├── biometric/
│   ├── mod.rs
│   ├── evidence_reference.rs
│   ├── subject_association.rs
│   ├── liveness_result_binding.rs
│   ├── verification_result_binding.rs
│   ├── alternative_verification.rs
│   └── retention_binding.rs
│
├── validation/
│   ├── mod.rs
│   ├── completeness.rs
│   ├── integrity_binding.rs
│   ├── authenticity_binding.rs
│   ├── expiry.rs
│   ├── independence.rs
│   ├── duplicate_evidence.rs
│   └── subject_association.rs
│
├── provenance/
│   ├── mod.rs
│   ├── issuer_reference.rs
│   ├── source_reference.rs
│   ├── acquisition_method.rs
│   ├── acquisition_time.rs
│   └── custody_binding.rs
│
├── inconsistencies/
│   ├── mod.rs
│   ├── conflicting_identifiers.rs
│   ├── conflicting_attributes.rs
│   ├── subject_mismatch.rs
│   ├── compromised_evidence_reference.rs
│   └── escalation_binding.rs
│
└── lifecycle/
    ├── mod.rs
    ├── acceptance.rs
    ├── rejection.rs
    ├── replacement.rs
    ├── expiration.rs
    ├── revocation.rs
    └── retention_binding.rs
```

The evidence subsystem shall own the association between identity claims and their supporting evidence.

It shall not own the underlying document content, cryptographic verification engine, OCR processing or biometric matching implementation.

### 14\. Supported identity documents

The following document categories shall be supported through references to `platform/documents/`.

| Category               | Supported evidence                                      |
| ---------------------- | ------------------------------------------------------- |
| Personal identity      | National ID, passport, driving licence                  |
| Civil identity         | Birth, marriage, death and citizenship certificates     |
| Residency              | Residence permit, tenancy agreement, utility bill       |
| Business identity      | Incorporation and registration certificates             |
| Institutional identity | Government establishment instruments, charters          |
| Tax identity           | Tax registration and clearance certificates             |
| Financial identity     | Bank statements, payslips, income declarations          |
| Employment             | Employment contracts, appointment letters               |
| Professional identity  | Qualifications, professional registrations and licences |
| Governance             | Constitutions, board resolutions, trust deeds           |
| Ownership              | Share registers, ownership declarations                 |
| Representation         | Powers of attorney, appointment documents               |
| Community identity     | Membership records, permitted community attestations    |
| Regulatory identity    | Operating licences and official certificates            |
| Other evidence         | Configurable evidence types                             |

The identity crate shall not maintain a competing document registry.

### 15\. Evidence semantics

Every accepted evidence association should identify:

* The relevant subject and profile.

* The claim or attribute being supported.

* The authoritative evidence reference and revision.

* The issuer and acquisition provenance.

* Its applicable validity period.

* Its verification and authenticity status.

* Any limitations or conflicting information.

* The applicable assessment requirements.

Two references to the same underlying document shall not automatically satisfy a requirement for independent evidence.

OCR extraction establishes what was extracted, not whether the source document is genuine.

### PART VI — VERIFICATION AND ASSURANCE

### 16\. Verification engine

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
│   ├── resolved_requirement.rs
│   ├── requirement_set.rs
│   ├── evidence_requirements.rs
│   └── alternative_evidence.rs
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
│   └── registration_verification.rs
│
├── evaluation/
│   ├── mod.rs
│   ├── evidence_evaluation.rs
│   ├── requirement_evaluation.rs
│   ├── verification_decision.rs
│   ├── decision_explanation.rs
│   └── uncertainty.rs
│
├── review/
│   ├── mod.rs
│   ├── manual_review.rs
│   ├── reviewer_reference.rs
│   ├── additional_evidence.rs
│   └── exception_review.rs
│
└── lifecycle/
    ├── mod.rs
    ├── submission.rs
    ├── assessment.rs
    ├── completion.rs
    ├── reassessment.rs
    ├── suspension.rs
    └── revocation.rs
```

The verification engine shall evaluate identity claims against resolved evidence requirements.

It shall not implement another security decision engine or general compliance determination engine.

### 17\. Verification lifecycle

Unverified

Identity claims have been recorded.

Evidence submitted

Supporting evidence is associated.

Under assessment

Applicable requirements are evaluated.

Assessment completed

Verified, partially verified, rejected or indeterminate.

Reassessment required

Evidence, policy or relevant attributes have changed.

Suspension, expiry, dispute and revocation are additional controlled transitions.

Verification status must be scoped to the actual claims assessed.

A verified address does not establish verified citizenship. A verified company registration does not establish verified beneficial ownership.

### 18\. Assurance

```text
src/assurance/
├── mod.rs
├── assurance_profile.rs
├── assurance_level.rs
├── assurance_requirement.rs
├── assurance_evaluation.rs
├── assurance_result.rs
├── verification_coverage.rs
├── limitations.rs
│
├── dimensions/
│   ├── mod.rs
│   ├── identity_existence.rs
│   ├── identity_uniqueness.rs
│   ├── attribute_reliability.rs
│   ├── evidence_authenticity.rs
│   ├── subject_association.rs
│   └── issuer_reliability.rs
│
└── lifecycle/
    ├── mod.rs
    ├── issuance.rs
    ├── validity.rs
    ├── reassessment.rs
    └── withdrawal.rs
```

Identity assurance shall represent the quality and coverage of identity evidence.

It must remain distinct from authentication assurance, financial risk, security risk and independent audit assurance.

Illustrative evidence classifications include self-declared, document-supported, independently verified and authority-attested. Their applicability and meaning shall be defined by versioned requirements rather than universal fixed scores.

### PART VII — KYC, KYB AND COUNTERPARTIES

### 19\. Know Your Customer

```text
src/customer_identity/
├── mod.rs
├── case.rs
├── case_registry.rs
├── customer_context.rs
├── customer_classification.rs
│
├── identification/
│   ├── mod.rs
│   ├── customer_identity.rs
│   ├── identity_attributes.rs
│   └── identity_evidence.rs
│
├── due_diligence/
│   ├── mod.rs
│   ├── requirement_binding.rs
│   ├── purpose_of_relationship.rs
│   ├── expected_activity_assertion.rs
│   ├── source_of_funds_evidence.rs
│   ├── source_of_wealth_evidence.rs
│   └── additional_evidence.rs
│
├── assessment/
│   ├── mod.rs
│   ├── identity_assessment.rs
│   ├── assurance_binding.rs
│   ├── risk_result_binding.rs
│   ├── screening_result_binding.rs
│   └── requirement_evaluation.rs
│
└── lifecycle/
    ├── mod.rs
    ├── onboarding.rs
    ├── review.rs
    ├── periodic_reassessment.rs
    └── closure.rs
```

The existing `kyc.rs` shall progressively delegate to this subsystem.

Applicable simplified, standard and enhanced due diligence requirements shall come from authoritative compliance policies.

Vimbai must not impose banking-grade KYC on every person maintaining a private Personal or Household Book.

### 20\. Know Your Business

```text
src/business_identity/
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
│   └── registration_status.rs
│
├── governance/
│   ├── mod.rs
│   ├── director_reference.rs
│   ├── officer_reference.rs
│   ├── trustee_reference.rs
│   └── representative_reference.rs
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
│   ├── ownership_evidence_assessment.rs
│   └── compliance_binding.rs
│
└── lifecycle/
    ├── mod.rs
    ├── onboarding.rs
    ├── registration_change.rs
    ├── ownership_change_binding.rs
    ├── reassessment.rs
    └── dissolution_binding.rs
```

Domain identity shall establish the identities of beneficial owners, controlling persons and legal representatives.

It shall not calculate ownership percentages, maintain share capital, execute share transfers or establish an independent ownership ledger.

### 21\. Counterparties

```text
src/counterparties/
├── mod.rs
├── counterparty_reference.rs
├── counterparty_identity.rs
├── counterparty_classification.rs
├── relationship_binding.rs
├── assurance_requirements.rs
│
├── roles/
│   ├── mod.rs
│   ├── customer.rs
│   ├── supplier.rs
│   ├── employee.rs
│   ├── lender.rs
│   ├── borrower.rs
│   ├── investor.rs
│   ├── donor.rs
│   ├── beneficiary.rs
│   └── institutional_participant.rs
│
└── transaction_binding/
    ├── mod.rs
    ├── participant_reference.rs
    ├── counterparty_assurance.rs
    ├── identity_evidence_binding.rs
    └── assurance_result.rs
```

Counterparty roles are contextual relationships, not necessarily separate identities.

For example, one person may simultaneously be an employee, customer, supplier and shareholder of an organisation.

The relevant domains shall reference that person's authorised identity rather than unnecessarily duplicate their complete personal information.

### 22\. Transaction identity boundaries

Domain identity shall support the identity-evidence portion of Know Your Transaction requirements.

| Functionality                             | Domain identity responsibility |
| ----------------------------------------- | ------------------------------ |
| Identify transaction participants         | Yes                            |
| Supply counterparty assurance             | Yes                            |
| Associate identity evidence               | Yes                            |
| Calculate transaction risk                | No                             |
| Monitor suspicious financial transactions | No                             |
| Determine AML compliance                  | No                             |
| Authorise financial transactions          | No                             |
| Execute payments                          | No                             |
| Post ledger entries                       | No                             |

The identity crate shall provide facts and assessments to authoritative consumers without becoming a financial transaction engine.

### PART VIII — IDENTITY RESOLUTION AND RELATIONSHIPS

### 23\. Identity resolution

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
│   └── confidence.rs
│
├── deduplication/
│   ├── mod.rs
│   ├── duplicate_candidate.rs
│   ├── duplicate_review.rs
│   ├── false_match.rs
│   └── resolution_outcome.rs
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
    ├── consolidation_request.rs
    ├── consolidation_plan.rs
    ├── reference_preservation.rs
    ├── conflict_resolution.rs
    ├── consolidation_result.rs
    └── correction.rs
```

Identity resolution shall support exact matching, evidence-supported matching, duplicate detection and authorised identity consolidation.

A matching name, address or telephone number alone must never automatically establish that two subjects are the same person.

Consolidation shall preserve historical references. Incorrect consolidation must be correctable where technically and legally appropriate.

Cross-Book matching must not occur without authorised scope and a lawful purpose.

### 24\. Relationships and representation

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
│   ├── family_relationship.rs
│   └── household_relationship.rs
│
├── organisational/
│   ├── mod.rs
│   ├── employee_reference.rs
│   ├── director_reference.rs
│   ├── officer_reference.rs
│   ├── trustee_reference.rs
│   └── membership_reference.rs
│
└── representation/
    ├── mod.rs
    ├── representative.rs
    ├── represented_subject.rs
    ├── representation_evidence.rs
    ├── representation_scope.rs
    ├── representation_validity.rs
    ├── representation_verification.rs
    └── termination_evidence.rs
```

Legal representation must be distinguished from Vimbai operational authorisation.

A person holding a power of attorney does not automatically receive administrative access to another person's Book.

Organisational membership remains with tenancy. Security delegation remains with the existing security and access-control infrastructure.

### PART IX — DIGITAL AND SOVEREIGN IDENTITY

### 25\. Identity attestations

The original design's `credentials/` subsystem shall be narrowed to economic identity attestations to avoid confusion with platform authentication credentials.

```text
src/identity_attestations/
├── mod.rs
├── attestation.rs
├── attestation_type.rs
├── attestation_schema.rs
├── attestation_registry.rs
├── issuer_reference.rs
├── subject_binding.rs
│
├── assertions/
│   ├── mod.rs
│   ├── identity_assertion.rs
│   ├── attribute_assertion.rs
│   ├── verification_assertion.rs
│   └── assurance_assertion.rs
│
├── verifiable_claims/
│   ├── mod.rs
│   ├── credential_reference.rs
│   ├── presentation_reference.rs
│   ├── proof_result_binding.rs
│   ├── selective_disclosure_binding.rs
│   └── semantic_validation.rs
│
└── lifecycle/
    ├── mod.rs
    ├── issuance_request.rs
    ├── issuance_result.rs
    ├── validity.rs
    ├── suspension.rs
    ├── revocation.rs
    └── replacement.rs
```

Identity attestations may support verifiable legal identity, professional qualifications, business registration, financial identity and other verified claims.

Cryptographic operations shall reuse approved existing providers.

The identity crate shall not implement another public-key infrastructure, key management service, cryptographic wallet or authentication token engine.

### 26\. Identity authorities

```text
src/authorities/
├── mod.rs
├── authority.rs
├── authority_registry.rs
├── authority_namespace.rs
├── authority_classification.rs
├── authority_capabilities.rs
├── authority_status.rs
├── authority_trust_binding.rs
│
├── sources/
│   ├── mod.rs
│   ├── civil_registry.rs
│   ├── company_registry.rs
│   ├── tax_authority.rs
│   ├── professional_registry.rs
│   ├── financial_institution.rs
│   ├── community_authority.rs
│   └── institutional_authority.rs
│
└── verification/
    ├── mod.rs
    ├── authority_reference.rs
    ├── authority_evidence.rs
    ├── authority_validity.rs
    └── verification_result.rs
```

Authorities shall be represented by their applicable identity-related capabilities.

An authority may be competent to establish one category of claim without being competent to establish another.

Community attestations may support identity establishment where applicable requirements permit them. They must not automatically be represented as equivalent to government-issued evidence.

### 27\. Economic identity exchange

```text
src/identity_exchange/
├── mod.rs
├── exchange_context.rs
├── external_subject_reference.rs
├── external_profile_reference.rs
├── identity_namespace.rs
├── external_authority.rs
│
├── exchange/
│   ├── mod.rs
│   ├── identity_request.rs
│   ├── identity_response.rs
│   ├── attribute_exchange.rs
│   ├── assurance_exchange.rs
│   └── evidence_reference_exchange.rs
│
├── equivalence/
│   ├── mod.rs
│   ├── identifier_equivalence.rs
│   ├── attribute_equivalence.rs
│   ├── assurance_equivalence.rs
│   └── issuer_acceptance_binding.rs
│
└── reconciliation/
    ├── mod.rs
    ├── conflicting_assertions.rs
    ├── namespace_resolution.rs
    ├── revision_resolution.rs
    └── exchange_outcome.rs
```

Independent Vimbai installations shall be capable of exchanging authorised economic identity assertions without requiring a universal central identity server.

Authentication federation belongs to platform identity.

Network communication belongs to integrations and adapters. Cryptographic trust and disclosure restrictions remain with security.

### 28\. Sovereignty guarantees

Vimbai shall support:

* Locally controlled identity records.

* Independent identity authorities.

* Self-hosted verification infrastructure.

* Authorised identity portability.

* Purpose-limited information exchange.

* Jurisdiction-aware identity evidence.

* Independent verification of supported attestations.

* Offline identity management.

Sovereignty is an architectural guarantee rather than a reason to create another general-purpose infrastructure subsystem.

### PART X — PRIVACY AND CONFIGURABLE POLICIES

### 29\. Identity-specific privacy

```text
src/privacy/
├── mod.rs
├── processing_purpose_reference.rs
├── lawful_basis_reference.rs
├── consent_reference.rs
├── identity_data_minimisation.rs
├── sensitive_attribute_reference.rs
│
├── disclosure/
│   ├── mod.rs
│   ├── disclosure_request.rs
│   ├── disclosure_projection.rs
│   ├── field_selection.rs
│   ├── selective_claim_projection.rs
│   └── disclosure_result.rs
│
├── corrections/
│   ├── mod.rs
│   ├── access_request_reference.rs
│   ├── correction_request.rs
│   ├── restriction_request_reference.rs
│   └── correction_outcome.rs
│
└── retention/
    ├── mod.rs
    ├── retention_policy_binding.rs
    ├── historical_reference_preservation.rs
    ├── disposal_request.rs
    └── disposal_result_binding.rs
```

The privacy subsystem shall implement identity-specific data projections and corrections.

General data protection, encryption, legal basis determination, security classification, retention policy enforcement and protective disclosure decisions shall remain with their authoritative owners.

Identity data shall not be exposed through search results, logs, exports, error messages or events merely because the requesting actor has access to another part of the Book.

### 30\. Identity policies

```text
src/policies/
├── mod.rs
├── identity_policy.rs
├── policy_registry.rs
├── policy_version.rs
├── policy_resolution.rs
├── applicability.rs
├── validation.rs
│
├── verification/
│   ├── mod.rs
│   ├── verification_requirements.rs
│   ├── alternative_evidence.rs
│   └── review_requirements.rs
│
├── assurance/
│   ├── mod.rs
│   ├── assurance_requirements.rs
│   ├── assurance_dimensions.rs
│   └── assurance_validity.rs
│
├── evidence_acceptance/
│   ├── mod.rs
│   ├── acceptable_evidence.rs
│   ├── evidence_independence.rs
│   ├── issuer_requirements.rs
│   └── evidence_validity.rs
│
└── external_requirements/
    ├── mod.rs
    ├── compliance_binding.rs
    ├── security_binding.rs
    ├── jurisdiction_binding.rs
    └── organisational_requirement_binding.rs
```

Identity policy shall define identity-specific evidence and assessment semantics.

It shall not duplicate the policy engines maintained by compliance, security or access-control.

All applicable policies shall be versioned, validated and effective-dated.

### 31\. Configurable policy assets

```text
policies/
├── README.md
├── registry.json
│
├── verification/
│   ├── definitions/
│   └── versions/
│
├── assurance/
│   ├── definitions/
│   └── versions/
│
├── evidence/
│   ├── acceptance/
│   ├── independence/
│   └── validity/
│
├── identifier_schemes/
│   ├── definitions/
│   └── versions/
│
├── subject_types/
│   ├── definitions/
│   └── versions/
│
└── compatibility/
    ├── mappings/
    └── migrations/
```

Jurisdiction-specific regulatory obligations shall be consumed from compliance rather than independently maintained here.

No universal document count, risk score, verification threshold or national identifier format shall be hardcoded.

Operational resource limits remain necessary, but they must be configurable and must not silently truncate identity records or verification results.

### PART XI — OFFLINE, CONCURRENT AND DISTRIBUTED OPERATION

### 32\. Offline identity

```text
src/offline/
├── mod.rs
├── offline_context.rs
├── local_registration.rs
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

| Operation                         | Offline behaviour                                              |
| --------------------------------- | -------------------------------------------------------------- |
| Create identity                   | Supported with applicable authorisation                        |
| Update profile                    | Supported with revision controls                               |
| Collect evidence                  | Supported                                                      |
| Assess locally available evidence | Supported within evidence limitations                          |
| Query remote authority            | Deferred when unavailable                                      |
| Verify externally issued proof    | Supported where necessary trusted material is available        |
| Check current remote revocation   | Cannot be guaranteed while disconnected                        |
| Review historical assessments     | Supported                                                      |
| Exchange identity assertions      | Deferred or locally supported according to available transport |
| Synchronise changes               | Reuse offline-sync                                             |

A disconnected device must never claim that an unavailable external authority has been consulted.

### 33\. Concurrency requirements

Identity shall define business-level concurrency invariants, including:

* Expected profile revisions.

* Concurrent registration conflicts.

* Concurrent evidence submissions.

* Verification state-transition guards.

* Identity consolidation conflicts.

* Attestation revocation conflicts.

* Policy version consistency.

* Idempotent request handling.

Runtime owns execution concurrency. Database adapters own transaction isolation and durability. Offline-sync owns replication.

Identity shall not implement another locking engine, distributed consensus system or replication protocol.

Last-write-wins must not silently resolve conflicting verified identity claims, identity consolidation or security-sensitive state changes.

### 34\. Distributed identity

Independent authorities may maintain different claims concerning the same subject.

Those differences shall be represented explicitly rather than forcing every identity into a single global record.

Distributed identity reconciliation shall distinguish:

| Condition             | Required treatment                               |
| --------------------- | ------------------------------------------------ |
| Equivalent claims     | Associate with provenance                        |
| Conflicting claims    | Preserve conflict and initiate review            |
| Different namespaces  | Maintain distinct identifiers                    |
| Stale evidence        | Mark applicable validity limitations             |
| Unavailable authority | Produce deferred or indeterminate result         |
| Unauthorised exchange | Reject through authoritative protective controls |

### PART XII — DISPUTES, LIFECYCLE AND RECOVERY

### 35\. Identity disputes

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

Individuals and authorised representatives shall have appropriate mechanisms to challenge incorrect identity information.

An identity discrepancy must not automatically classify a person as fraudulent.

Security incidents, fraud investigations and general incident remediation shall be referred to the authoritative components.

### 36\. Identity lifecycle

```text
src/lifecycle/
├── mod.rs
├── lifecycle_state.rs
├── transition.rs
├── transition_validation.rs
│
├── transitions/
│   ├── mod.rs
│   ├── registration.rs
│   ├── activation.rs
│   ├── suspension.rs
│   ├── reactivation.rs
│   ├── retirement.rs
│   ├── archival.rs
│   ├── subject_death_evidence.rs
│   └── entity_dissolution_evidence.rs
│
├── revisions/
│   ├── mod.rs
│   ├── revision.rs
│   ├── revision_guard.rs
│   ├── effective_date.rs
│   ├── correction.rs
│   └── historical_reference.rs
│
├── reassessment/
│   ├── mod.rs
│   ├── evidence_expiry.rs
│   ├── assurance_expiry.rs
│   ├── authority_status_change.rs
│   ├── registration_status_change.rs
│   ├── attribute_change.rs
│   ├── conflicting_evidence.rs
│   └── reassessment_trigger.rs
│
└── reconciliation/
    ├── mod.rs
    ├── incomplete_registration.rs
    ├── incomplete_verification.rs
    ├── incomplete_evidence_submission.rs
    ├── incomplete_identity_consolidation.rs
    ├── uncertain_external_result.rs
    └── reconciliation_result.rs
```

A deceased person or dissolved legal entity shall remain historically referentially valid.

Current operational eligibility must be determined separately.

### 37\. Recovery requirements

Identity shall support safe reconciliation following:

* Power loss.

* Process interruption.

* Interrupted identity registration.

* Interrupted verification.

* Incomplete evidence submission.

* Uncertain external verification outcomes.

* Interrupted identity consolidation.

* Storage transaction failure.

* Network partition.

An interrupted verification must never become successful merely because the operation was restarted.

General disaster recovery, encrypted Book restoration, storage repair and infrastructure recovery remain outside this crate.

### PART XIII — CROSS-COMPONENT INTEGRATION

### 38\. Integration directory

```text
src/integration/
├── mod.rs
│
├── platform_identity/
│   ├── mod.rs
│   ├── account_reference.rs
│   ├── authenticated_actor_reference.rs
│   └── subject_account_binding.rs
│
├── access_control/
│   ├── mod.rs
│   ├── permission_reference.rs
│   ├── rbac_result_binding.rs
│   └── abac_attribute_binding.rs
│
├── security/
│   ├── mod.rs
│   ├── security_context_reference.rs
│   ├── verification_authority_reference.rs
│   ├── protective_decision_reference.rs
│   ├── obligation_reference.rs
│   └── security_evidence_binding.rs
│
├── tenancy/
│   ├── mod.rs
│   ├── organisation_reference.rs
│   ├── membership_reference.rs
│   └── scope_binding.rs
│
├── books/
│   ├── mod.rs
│   ├── book_reference.rs
│   ├── component_descriptor.rs
│   ├── snapshot_binding.rs
│   ├── portability_binding.rs
│   └── restoration_binding.rs
│
├── documents/
│   ├── mod.rs
│   ├── document_reference.rs
│   ├── document_revision_binding.rs
│   └── document_status_binding.rs
│
├── compliance/
│   ├── mod.rs
│   ├── due_diligence_requirements.rs
│   ├── screening_request_reference.rs
│   ├── subject_mapping.rs
│   ├── screening_result_binding.rs
│   └── result_validity_binding.rs
│
├── risk/
│   ├── mod.rs
│   ├── identity_risk_signal.rs
│   └── risk_assessment_binding.rs
│
├── ownership/
│   ├── mod.rs
│   ├── ownership_reference.rs
│   ├── beneficial_owner_reference.rs
│   └── controlling_person_reference.rs
│
├── multimodal/
│   ├── mod.rs
│   ├── extraction_result_reference.rs
│   └── extracted_attribute_binding.rs
│
├── accounting/
│   ├── mod.rs
│   ├── economic_participant_reference.rs
│   └── counterparty_reference.rs
│
├── audit/
│   ├── mod.rs
│   ├── assessment_evidence_reference.rs
│   └── historical_record_binding.rs
│
└── offline_sync/
    ├── mod.rs
    ├── change_descriptor.rs
    ├── revision_binding.rs
    └── reconciliation_binding.rs
```

These files are candidate contract bindings. They shall only be implemented where an existing authoritative interface cannot already be reused directly.

Their presence must not imply direct dependencies between domain crates.

Application orchestration shall supply the relevant authoritative inputs.

### 39\. Security integration

The existing local security implementation specified in `SECURITY_CONTRACT.md` shall be reused.

Domain identity shall not independently implement:

| Prohibited duplicate               | Authoritative responsibility         |
| ---------------------------------- | ------------------------------------ |
| Zero-trust evaluation              | Security                             |
| Security context construction      | Existing security infrastructure     |
| Authentication assurance           | Platform identity and security       |
| Security approvals                 | Existing security and workflow       |
| Security delegation                | Existing security and access-control |
| Data classification                | Security                             |
| Encryption and key management      | Approved security infrastructure     |
| Field-level protective enforcement | Security and access-control          |
| Security evidence generation       | Existing security infrastructure     |
| Threat detection                   | Security                             |
| Incident response                  | Security                             |
| Quarantine                         | Security                             |
| Security recovery                  | Security                             |

Identity may specify that an operation requires an authorised reviewer. It shall not implement an independent mechanism for establishing whether the reviewer is authorised.

### 40\. End-to-end identity operation

1\. Platform identity

Establish authenticated actor.

2\. Tenancy and Book scope

Establish authorised resource boundaries.

3\. Access-control

Resolve applicable permissions.

4\. Security

Evaluate protective requirements and mandatory obligations.

5\. Application

Coordinate authoritative evidence and applicable compliance requirements.

6\. Domain identity

Validate identity inputs and evaluate evidence.

7\. Database adapters

Persist accepted identity changes consistently.

8\. Events and audit integration

Publish authorised outcomes and preserve required evidence.

Illustrative orchestration. Actual execution order and enforcement interfaces must follow the existing security contract, including any required revalidation before persistence.

### 41\. Ledger-core integration

Domain identity shall provide stable authorised participant references.

It shall not implement:

* Double-entry accounting.

* Journal posting.

* Debit and credit balancing.

* Financial transaction validation.

* Ledger hashing or chain verification.

* Ledger reversals.

* Account balance calculation.

* Financial period management.

* Financial transaction isolation mechanisms.

Identity corrections must not rewrite historical ledger entries.

Where an economic participant's name changes, financial records shall retain their original authoritative references and applicable historical presentation information.

Passport numbers, biometric information and complete identity documents must not unnecessarily be embedded in immutable financial entries.

### PART XIV — BOOKS AND ENCRYPTED PORTABILITY

### 42\. Universal Book support

| Book type                  | Identity application                    |
| -------------------------- | --------------------------------------- |
| Personal                   | Personal and counterparty identities    |
| Household                  | Family members and dependents           |
| Community                  | Members, contributors and beneficiaries |
| Sole trader                | Proprietor, customers and suppliers     |
| Partnership                | Partners and representatives            |
| Company                    | Employees, directors and counterparties |
| Cooperative                | Members and economic participants       |
| Nonprofit                  | Donors, trustees and beneficiaries      |
| Foundation                 | Founders, trustees and beneficiaries    |
| Trust                      | Settlors, trustees and beneficiaries    |
| Estate                     | Executors and beneficiaries             |
| Government                 | Citizens, authorities and institutions  |
| International organisation | Cross-jurisdictional participants       |
| Custom Book                | Configurable identity requirements      |

Adding another Book type shall not require rewriting the identity engine.

### 43\. Encrypted Book format integration

The previously proposed universal encrypted Book architecture shall include authorised identity records through component contracts.

| Proposed format | Identity contribution                                           |
| --------------- | --------------------------------------------------------------- |
| .vbook          | Book-scoped identity records and applicable evidence references |
| .vbooks         | Independently protected identity components for each Book       |
| .vbackup        | Consistent identity snapshot                                    |
| .vdelta         | Authorised incremental identity changes                         |
| .vdoc           | Identity evidence associations where applicable                 |
| .vtemplate      | Identity schemas without unintended personal information        |

Domain identity shall define which identity records constitute a consistent snapshot.

The Books infrastructure shall own container encoding, encryption, streaming, backup and restoration orchestration.

A Book export must not inadvertently include unrelated organisational identities, authentication credentials, private keys or security secrets.

### PART XV — EVENTS, QUERIES AND SCALABILITY

### 44\. Domain events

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
├── identity_consolidated.rs
├── attestation_revoked.rs
├── reassessment_required.rs
├── disclosure_recorded.rs
└── publication_binding.rs
```

Events shall contain only the identity information required for their authorised purpose.

Event transport, delivery, retries and subscriptions shall reuse platform events and runtime infrastructure.

### 45\. Queries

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

The existing fixed 500-record subject lookup shall be replaced with appropriately scoped, indexed queries.

Database adapters shall own physical indexing and database-specific query execution.

Identity shall own the meaning of the query and the applicable identity-specific result projection.

### 46\. Resource-aware workloads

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

Vimbai shall support identity workloads ranging from one locally maintained identity to large institutional identity datasets.

Identity workloads must support configurable batching, pagination, streaming, cancellation, checkpointing and bounded resource consumption through existing runtime and persistence mechanisms.

There shall be no arbitrary architectural maximum number of subjects, profiles, identifiers, evidence references or verification cases.

### 47\. Bulk identity import

```text
src/import/
├── mod.rs
├── import_request.rs
├── source_mapping.rs
├── subject_mapping.rs
├── attribute_mapping.rs
├── identifier_mapping.rs
├── evidence_mapping.rs
├── duplicate_resolution_binding.rs
├── validation.rs
├── preview.rs
├── import_outcome.rs
└── reconciliation.rs
```

Supported migration sources shall include existing financial systems, spreadsheets, paper records, scanned documents and authorised external identity records.

File parsing and multimodal extraction shall reuse the appropriate components.

Imported identity claims must retain provenance and must not automatically become verified.

### PART XVI — MACHINE-READABLE CONTRACTS

### 48\. Contract structure

The existing repository's authoritative published-contract conventions must be preserved. The following crate-local schemas shall only exist where they are not duplicates of authoritative root contracts.

```text
contracts/
├── README.md
├── registry.json
│
├── schemas/
│   ├── subject.schema.json
│   ├── identity-profile.schema.json
│   ├── identity-attribute.schema.json
│   ├── identity-identifier.schema.json
│   ├── identity-assertion.schema.json
│   ├── identity-evidence.schema.json
│   ├── identity-authority.schema.json
│   ├── verification-request.schema.json
│   ├── verification-result.schema.json
│   ├── assurance-profile.schema.json
│   ├── assurance-result.schema.json
│   ├── customer-identity-case.schema.json
│   ├── business-identity-case.schema.json
│   ├── counterparty-identity.schema.json
│   ├── identity-relationship.schema.json
│   ├── representation-evidence.schema.json
│   ├── identity-attestation.schema.json
│   ├── identity-disclosure.schema.json
│   ├── identity-dispute.schema.json
│   ├── exchanged-assertion.schema.json
│   ├── identity-operation.schema.json
│   └── identity-event.schema.json
│
├── requirements/
│   ├── invariants.json
│   ├── functional-requirements.json
│   ├── integration-requirements.json
│   └── acceptance-criteria.json
│
├── state_machines/
│   ├── profile-lifecycle.json
│   ├── evidence-lifecycle.json
│   ├── verification-lifecycle.json
│   └── attestation-lifecycle.json
│
└── compatibility/
    ├── supported-versions.json
    ├── legacy-mappings.json
    └── migration-requirements.json
```

Every machine-readable contract shall identify its version, authoritative owner, validation requirements, privacy restrictions and compatibility guarantees.

Schemas must not independently redefine types already owned by another component.

### PART XVII — EXISTING IMPLEMENTATION MIGRATION

### 49\. Existing weaknesses requiring correction

The existing design and inspected `kyc.rs` identify the following weaknesses.

| Existing behaviour                                    | Required production behaviour                         |
| ----------------------------------------------------- | ----------------------------------------------------- |
| Two documents automatically establish verification    | Evidence-based assessment                             |
| Duplicate document strings can satisfy document count | Evaluate evidence independence                        |
| Verified risk score fixed at 20                       | Consume authoritative risk result                     |
| Unverified risk score fixed at 80                     | Represent identity uncertainty separately             |
| Initial risk score zero                               | Explicitly represent unassessed risk                  |
| Request-supplied verification timestamps              | Authoritative recorded time and separate claimed time |
| Annual income parsed using f64                        | Exact monetary representation                         |
| Invalid values become zero                            | Explicit validation and unknown states                |
| Lookup limited to 500 records                         | Indexed, scoped lookup                                |
| Earliest matching profile wins                        | Explicit identity resolution                          |
| Verification replaces document list                   | Preserve evidence history                             |
| Failed reassessment may leave old verified status     | Explicit reassessment lifecycle                       |
| Extensive personal information returned               | Authorised disclosure projection                      |

### 50\. Migration subsystem

```text
src/migration/
├── mod.rs
├── migration_plan.rs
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
├── migration_checkpoint.rs
├── migration_receipt.rs
└── reconciliation.rs
```

Migration shall preserve existing identity identifiers, financial profile references and historical verification evidence.

A profile previously marked verified through the two-document-count rule shall retain that historical fact, but it must not automatically receive stronger production assurance.

Monetary precision already lost through legacy floating-point conversion must not be represented as recoverable unless authoritative original data is available.

### 51\. Compatibility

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

The existing public operations shall be migrated progressively.

| Existing operation    | Future direction                       |
| --------------------- | -------------------------------------- |
| create_profile()      | Expanded profile registration          |
| get_profile()         | Authorised profile query               |
| verify_profile()      | Evidence-based verification assessment |
| profile_for_subject() | Explicit scoped identity resolution    |

Compatibility must not preserve insecure verification behaviour as an authoritative production mechanism.

There shall be no separate permanent V2 identity engine.

### PART XVIII — TESTING AND VERIFICATION

### 52\. Comprehensive test structure

```text
tests/
├── conformance/
├── integration/
├── foundation/
├── subjects/
├── profiles/
├── attributes/
├── identifiers/
│
├── evidence/
│   ├── duplicate_evidence.rs
│   ├── evidence_independence.rs
│   ├── evidence_expiry.rs
│   ├── conflicting_evidence.rs
│   └── subject_association.rs
│
├── verification/
│   ├── insufficient_evidence.rs
│   ├── invalid_document.rs
│   ├── duplicate_document.rs
│   ├── forged_assertion.rs
│   ├── verification_expiry.rs
│   ├── verification_revocation.rs
│   └── indeterminate_result.rs
│
├── assurance/
├── customer_identity/
├── business_identity/
├── counterparties/
├── resolution/
├── relationships/
├── attestations/
├── authorities/
├── identity_exchange/
├── privacy/
├── biometric_evidence/
├── disputes/
├── lifecycle/
│
├── security_integration/
├── platform_identity_integration/
├── access_control_integration/
├── tenancy_integration/
├── documents_integration/
├── books_integration/
├── compliance_integration/
├── ledger_reference_integrity/
│
├── concurrency/
├── distributed/
├── offline/
├── recovery/
├── fault_injection/
├── property/
├── fuzz/
├── migration/
├── compatibility/
└── scale/
```

Tests shall verify identity-specific behaviour and integration contracts.

They shall not duplicate complete security, ledger-core or database-engine test suites.

### 53\. Benchmark structure

```text
benches/
├── subject_registration.rs
├── profile_lookup.rs
├── identifier_lookup.rs
├── attribute_search.rs
├── evidence_validation.rs
├── verification_evaluation.rs
├── identity_resolution.rs
├── duplicate_detection.rs
├── bulk_import.rs
├── exchanged_identity_resolution.rs
└── concurrent_workloads.rs
```

Benchmarks shall measure throughput, latency, memory consumption, resource utilisation and behaviour under representative workload profiles.

Performance targets shall be justified by actual hardware and deployment requirements rather than invented universal figures.

### 54\. Fixtures and examples

```text
fixtures/
├── synthetic_subjects/
├── synthetic_profiles/
├── synthetic_identifiers/
├── synthetic_evidence/
├── verification_cases/
├── assurance_cases/
├── conflicting_claims/
├── migration_cases/
├── offline_cases/
└── compatibility_cases/

examples/
├── register_subject.rs
├── create_financial_profile.rs
├── associate_identity_evidence.rs
├── assess_identity.rs
├── resolve_duplicate.rs
├── register_business_identity.rs
└── consume_identity_assurance.rs
```

Fixtures must use synthetic or appropriately authorised data. Real identity documents, national identification numbers and private biometric information must not be committed unnecessarily.

### PART XIX — COMPLETE DOCUMENTATION ARCHITECTURE

### 55\. Root documentation

All the documents discussed in this conversation shall be included in the reconciled documentation architecture, subject to preserving existing authoritative equivalents.

```text
rust/crates/domains/identity/
├── AGENTS.md
├── Cargo.toml
├── README.md
├── IDENTITY-DESIGN.md
├── IDENTITY-CONTRACT.md
└── CHANGELOG.md
```

| Document             | Mandatory contents                                                                                                     |
| -------------------- | ---------------------------------------------------------------------------------------------------------------------- |
| AGENTS.md            | Engineering rules, repository governance, Safe Rust, dependency restrictions, verification and completion requirements |
| Cargo.toml           | Package identity, approved dependencies, features, targets and lints                                                   |
| README.md            | Purpose, usage, public interfaces, build instructions, testing and limitations                                         |
| IDENTITY-DESIGN.md   | Complete authoritative architecture, ownership, source tree and requirements                                           |
| IDENTITY-CONTRACT.md | Normative implementation behaviour, interfaces, invariants, errors and acceptance criteria                             |
| CHANGELOG.md         | Controlled history of design, implementation, compatibility and migration changes                                      |

The existing `IDENTITY-DESIGN.md` shall be revised in place.

### 56\. Specialised documentation

```text
docs/
├── RESPONSIBILITY_BOUNDARIES.md
├── DEPENDENCY_CONTRACT.md
├── DATA_MODEL.md
├── INVARIANTS.md
├── SECURITY_INTEGRATION.md
├── PLATFORM_IDENTITY_INTEGRATION.md
├── BOOKS_INTEGRATION.md
├── DOCUMENTS_INTEGRATION.md
├── ACCESS_CONTROL_INTEGRATION.md
├── COMPLIANCE_INTEGRATION.md
├── OFFLINE_INTEGRATION.md
├── MIGRATION.md
├── VERIFICATION.md
├── IMPLEMENTATION_PLAN.md
├── READINESS.md
│
├── architecture/
├── subsystems/
├── components/
├── operations/
└── evidence/
```

### 57\. Mandatory contents of specialised documents

| Document                         | Required specification                                                                 |
| -------------------------------- | -------------------------------------------------------------------------------------- |
| RESPONSIBILITY_BOUNDARIES.md     | Authoritative ownership, non-scope, prohibited duplication and conflict resolution     |
| DEPENDENCY_CONTRACT.md           | Approved dependencies, interfaces, direction, compatibility and failure behaviour      |
| DATA_MODEL.md                    | Entities, fields, types, relationships, provenance, persistence and versioning         |
| INVARIANTS.md                    | Stable invariant identifiers and corresponding verification requirements               |
| SECURITY_INTEGRATION.md          | Existing security contract references, protective decisions and mandatory obligations  |
| PLATFORM_IDENTITY_INTEGRATION.md | Account associations, actor/subject separation and authentication evidence             |
| BOOKS_INTEGRATION.md             | Book scope, component registration, encrypted portability, backup and restoration      |
| DOCUMENTS_INTEGRATION.md         | Evidence references, document revisions, validity, authenticity and extraction results |
| ACCESS_CONTROL_INTEGRATION.md    | Permission references, authoritative attributes and disclosure restrictions            |
| COMPLIANCE_INTEGRATION.md        | Applicable KYC/KYB obligations, screening results and regulatory requirements          |
| OFFLINE_INTEGRATION.md           | Disconnected operation, stale evidence, conflicts and reconciliation                   |
| MIGRATION.md                     | Legacy mapping, compatibility, recovery and migration acceptance                       |
| VERIFICATION.md                  | Test categories, execution procedures, fixtures and acceptance evidence                |
| IMPLEMENTATION_PLAN.md           | Dependency-first implementation tasks and prerequisites                                |
| READINESS.md                     | Actual assessed readiness, unresolved issues and verification evidence                 |

Each document shall elaborate its assigned responsibility without reproducing the master design.

### 58\. Architecture documentation

```text
docs/architecture/
├── OVERVIEW.md
├── SUBJECT_MODEL.md
├── PROFILE_MODEL.md
├── ATTRIBUTE_MODEL.md
├── IDENTIFIER_MODEL.md
├── EVIDENCE_MODEL.md
├── VERIFICATION_MODEL.md
├── ASSURANCE_MODEL.md
├── AUTHORITY_MODEL.md
├── RELATIONSHIP_MODEL.md
├── ATTESTATION_MODEL.md
├── IDENTITY_EXCHANGE_MODEL.md
├── PRIVACY_MODEL.md
├── CONCURRENCY_MODEL.md
└── LIFECYCLE_MODEL.md
```

These documents shall explain relationships between subsystems and architectural decisions that cannot be adequately expressed in individual source-file contracts.

### 59\. Subsystem documentation

```text
docs/subsystems/
├── FOUNDATION.md
├── CONTRACTS.md
├── SUBJECTS.md
├── PROFILES.md
├── ATTRIBUTES.md
├── IDENTIFIERS.md
├── EVIDENCE.md
├── VERIFICATION.md
├── ASSURANCE.md
├── CUSTOMER_IDENTITY.md
├── BUSINESS_IDENTITY.md
├── COUNTERPARTIES.md
├── RESOLUTION.md
├── RELATIONSHIPS.md
├── IDENTITY_ATTESTATIONS.md
├── AUTHORITIES.md
├── IDENTITY_EXCHANGE.md
├── PRIVACY.md
├── POLICIES.md
├── OFFLINE.md
├── DISPUTES.md
├── LIFECYCLE.md
├── INTEGRATION.md
├── EVENTS.md
├── QUERIES.md
├── WORKLOADS.md
├── IMPORT.md
├── MIGRATION.md
└── COMPATIBILITY.md
```

Where a subsystem document would merely repeat another authoritative document, it should instead reference that document.

### 60\. Individual source-file contracts

The `docs/components/` structure shall mirror the approved source tree.

```text
docs/components/
├── LIB-CONTRACT.md
├── KYC-LEGACY-CONTRACT.md
├── ERROR-CONTRACT.md
├── RESULT-CONTRACT.md
│
├── foundation/
│   ├── DESIGN.md
│   ├── MOD-CONTRACT.md
│   ├── SUBJECT-ID-CONTRACT.md
│   ├── PROFILE-ID-CONTRACT.md
│   ├── EVIDENCE-ID-CONTRACT.md
│   └── INVARIANTS-CONTRACT.md
│
├── subjects/
│   ├── DESIGN.md
│   ├── SUBJECT-CONTRACT.md
│   ├── SUBJECT-TYPE-CONTRACT.md
│   └── natural_person/
│       ├── DESIGN.md
│       ├── PERSON-CONTRACT.md
│       └── CIVIL-IDENTITY-CONTRACT.md
│
├── evidence/
│   ├── DESIGN.md
│   ├── EVIDENCE-CONTRACT.md
│   ├── documents/
│   ├── biometric/
│   ├── validation/
│   └── provenance/
│
├── verification/
│   ├── DESIGN.md
│   ├── VERIFICATION-REQUEST-CONTRACT.md
│   ├── VERIFICATION-RESULT-CONTRACT.md
│   ├── requirements/
│   ├── checks/
│   ├── evaluation/
│   └── lifecycle/
│
└── ... # Mirror every remaining approved source path
```

The example above illustrates the required mapping convention. The final file-level documentation inventory must cover every approved source file, including nested modules, rather than treating the ellipsis as a completed specification.

### 61\. Mandatory sections for every file-level contract

Every implementation file shall have a corresponding contract containing the following applicable sections.

| Section             | Specification                              |
| ------------------- | ------------------------------------------ |
| PURPOSE             | Exact reason the file exists               |
| STATUS              | Proposed, implemented, verified or frozen  |
| OWNERSHIP           | Authoritative responsibility               |
| SCOPE               | Included functionality                     |
| NON_SCOPE           | Explicit exclusions                        |
| DEPENDENCIES        | Approved dependencies                      |
| CONSUMERS           | Components consuming the interface         |
| PUBLIC_INTERFACES   | Types, traits, functions and methods       |
| INPUTS              | Input semantics and validation             |
| OUTPUTS             | Output semantics and guarantees            |
| PRECONDITIONS       | Required conditions                        |
| POSTCONDITIONS      | Successful-operation guarantees            |
| INVARIANTS          | Conditions that must remain true           |
| ALGORITHMS          | Required processing semantics              |
| STATE_TRANSITIONS   | Permitted state changes                    |
| PERSISTENCE         | Authoritative storage requirements         |
| ATOMICITY           | Transaction requirements                   |
| CONCURRENCY         | Concurrent-operation behaviour             |
| IDEMPOTENCY         | Repeated-operation guarantees              |
| DETERMINISM         | Reproducibility requirements               |
| SECURITY            | Existing authoritative security references |
| PRIVACY             | Data minimisation and disclosure           |
| OFFLINE_BEHAVIOUR   | Disconnected-operation requirements        |
| RESOURCE_BEHAVIOUR  | Memory, CPU and storage requirements       |
| SCALABILITY         | Expected growth characteristics            |
| FAILURE_MODES       | Errors and failure handling                |
| RECOVERY            | Reconciliation requirements                |
| COMPATIBILITY       | Interface and data compatibility           |
| OBSERVABILITY       | Permitted diagnostics                      |
| TESTS               | Required verification cases                |
| ACCEPTANCE_CRITERIA | Conditions for completion                  |
| FREEZE_CRITERIA     | Conditions for design approval             |
| TRACEABILITY        | Requirement and evidence references        |

Non-applicable sections shall explicitly state why they do not apply rather than introduce unnecessary functionality.

### PART XX — NORMATIVE IMPLEMENTATION REQUIREMENTS

### 62\. Principal invariants

| Requirement ID | Mandatory invariant                                                      |
| -------------- | ------------------------------------------------------------------------ |
| ID-INV-001     | Every profile references an identifiable subject                         |
| ID-INV-002     | Subjects need not have Vimbai authentication accounts                    |
| ID-INV-003     | Identity records remain within authorised scope                          |
| ID-INV-004     | Verification outcomes reference supporting evidence                      |
| ID-INV-005     | Missing mandatory evidence cannot establish verification                 |
| ID-INV-006     | Duplicate evidence cannot falsely satisfy independence requirements      |
| ID-INV-007     | Historical assessments remain appropriately traceable                    |
| ID-INV-008     | Expired evidence cannot establish unsupported current validity           |
| ID-INV-009     | Identity verification cannot independently grant permissions             |
| ID-INV-010     | Monetary declarations use exact monetary representation                  |
| ID-INV-011     | Identity operations cannot bypass security                               |
| ID-INV-012     | Identity corrections cannot rewrite ledger history                       |
| ID-INV-013     | Distinct subjects cannot be silently merged                              |
| ID-INV-014     | Invalid lifecycle transitions are rejected                               |
| ID-INV-015     | Unavailable providers cannot produce fabricated results                  |
| ID-INV-016     | Imported identities are not automatically verified                       |
| ID-INV-017     | Authentication and economic identity remain distinct                     |
| ID-INV-018     | External identity assertions retain provenance                           |
| ID-INV-019     | Unauthorised cross-Book disclosure is prohibited                         |
| ID-INV-020     | Interrupted operations cannot fabricate successful outcomes              |
| ID-INV-021     | Every authoritative identity type has one implementation owner           |
| ID-INV-022     | Unknown identity attributes remain distinguishable from known values     |
| ID-INV-023     | Historical references survive authorised identity correction             |
| ID-INV-024     | Regulatory compliance decisions remain with compliance                   |
| ID-INV-025     | Cryptographic and security operations reuse authoritative infrastructure |

These are proposed stable requirement identifiers. They must be reconciled against any existing requirement namespace before being frozen.

### 63\. Error semantics

The crate shall distinguish errors such as:

```text
InvalidSubject
InvalidProfile
InvalidIdentifier
InvalidAttribute
InvalidEvidence
InsufficientEvidence
ConflictingEvidence
DuplicateCandidate
AmbiguousIdentity
ExpiredEvidence
RevokedEvidence
UnsupportedScheme
InvalidTransition
RevisionConflict
ScopeViolation
AuthorisationRequired
SecurityRequirementUnsatisfied
AuthorityUnavailable
VerificationDeferred
VerificationIndeterminate
PersistenceFailure
MigrationFailure
ResourceBudgetExceeded
UnsupportedContractVersion
```

These names describe proposed error categories, not existing Rust enum variants.

Identity errors must not expose unnecessary sensitive information.

An error response shall not reveal whether an identity exists outside the requesting actor's authorised scope.

### 64\. International interoperability

The architecture should accommodate applicable identity-related standards through versioned interfaces, including:

| Standard or framework      | Application                                    |
| -------------------------- | ---------------------------------------------- |
| ISO 17442                  | Legal Entity Identifiers                       |
| ISO 3166                   | Country and territory references               |
| ICAO Doc 9303              | Machine-readable travel document references    |
| W3C Verifiable Credentials | Verifiable identity claims                     |
| W3C DID specifications     | Decentralised identifier interoperability      |
| ISO/IEC 29115              | Relevant identity assurance concepts           |
| NIST SP 800-63             | Applicable digital identity proofing concepts  |
| FATF recommendations       | Compliance-supplied due diligence requirements |

The actual versions, supported profiles and conformance requirements must be selected and verified during implementation.

Listing a standard does not establish compliance with it.

### PART XXI — IMPLEMENTATION SEQUENCE

### 65\. Dependency-first development

| Phase | Required deliverable                                   |
| ----- | ------------------------------------------------------ |
| 1     | Complete repository and existing design reconciliation |
| 2     | Local security contract reconciliation                 |
| 3     | Authoritative ownership and dependency contracts       |
| 4     | Legacy implementation regression tests                 |
| 5     | Foundation and identity-specific contracts             |
| 6     | Subjects and identifiers                               |
| 7     | Profiles and attributes                                |
| 8     | Evidence associations and provenance                   |
| 9     | Verification requirements and assessment               |
| 10    | Identity assurance                                     |
| 11    | KYC and KYB expansion                                  |
| 12    | Counterparty identity                                  |
| 13    | Identity resolution and relationships                  |
| 14    | Authorities and identity attestations                  |
| 15    | Identity exchange                                      |
| 16    | Privacy projections and disputes                       |
| 17    | Lifecycle and reassessment                             |
| 18    | Security and access-control integration                |
| 19    | Documents, multimodal and compliance integration       |
| 20    | Books and portability integration                      |
| 21    | Offline and concurrent reconciliation                  |
| 22    | Events, queries and resource-aware workloads           |
| 23    | Legacy migration and compatibility                     |
| 24    | Conformance, recovery and scalability verification     |
| 25    | Readiness assessment and controlled freeze             |

Implementation shall deliver complete working capabilities, not empty modules or placeholders.

Dependencies that are not yet available must be explicitly recorded as blockers rather than replaced with fabricated implementations.

### PART XXII — D4 DESIGN READINESS

### 66\. Mandatory freeze requirements

Before D4 readiness can be certified, the following must be demonstrated using Vimbai's authoritative readiness definitions.

### Design freeze checklist

Required evidence — not a claim of completed work

Existing IDENTITY-DESIGN.md fully reconciled

Complete repository governance reviewed

Authoritative ownership established

Local SECURITY_CONTRACT.md inspected

No duplicate security functionality

No duplicate platform identity functionality

No duplicate ledger-core functionality

Complete approved source tree

Every source file has an implementation contract

Machine-readable contracts reconciled

Public interfaces specified

Data models and invariants specified

Dependency graph validated

Existing consumers identified

Migration semantics specified

Offline and concurrency semantics specified

Failure and recovery semantics specified

Security integration interfaces verified

Verification and acceptance criteria specified

Unresolved architectural decisions resolved

### 67\. Production acceptance requirements

Subsequent implementation verification shall demonstrate:

| Area                 | Required evidence                                              |
| -------------------- | -------------------------------------------------------------- |
| Identity correctness | Verified claims correspond to applicable evidence              |
| Verification         | No false verification from document counting                   |
| Privacy              | No unauthorised identity disclosure                            |
| Isolation            | No cross-Book or cross-tenant leakage                          |
| Concurrency          | Conflicting operations preserve invariants                     |
| Recovery             | Interrupted operations reconcile correctly                     |
| Compatibility        | Existing consumers remain supported through approved migration |
| Security             | Existing security enforcement is integrated                    |
| Financial integrity  | Identity operations cannot bypass ledger invariants            |
| Offline operation    | Unavailable evidence is represented accurately                 |
| Scalability          | Measured resource behaviour across supported deployments       |
| Migration            | Existing records and historical references preserved           |

D4 design readiness and production implementation readiness are separate assessments.

### PART XXIII — RECONCILIATION OF THE ORIGINAL DESIGN

### 68\. Changes to the existing architecture

| Original proposed subsystem | Revised direction                                                  |
| --------------------------- | ------------------------------------------------------------------ |
| model/                      | Consolidate authoritative types into their owning subsystems       |
| documents/                  | Move identity-specific associations into evidence/documents/       |
| screening/                  | Narrow into compliance integration                                 |
| transaction_identity/       | Consolidate into counterparty identity bindings                    |
| credentials/                | Narrow into identity attestations                                  |
| federation/                 | Narrow into economic identity exchange                             |
| biometric_evidence/         | Consolidate into evidence/biometric/                               |
| sovereignty/                | Preserve architectural guarantees without competing infrastructure |
| distributed/                | Consolidate identity-specific reconciliation                       |
| concurrency/                | Specify business invariants within authoritative modules           |
| security/                   | Reuse existing security through integration contracts              |
| fraud_evidence/             | Consolidate identity inconsistency evidence                        |
| recovery/                   | Consolidate operation-specific lifecycle reconciliation            |
| monitoring/                 | Consolidate into lifecycle reassessment                            |
| schemas/                    | Reconcile with authoritative contract schemas                      |
| kyc.rs                      | Preserve as compatibility entry point                              |
| kyc/                        | Implement internally through customer identity                     |
| kyb/                        | Implement internally through business identity                     |

These changes remove competing implementation ownership without removing the corresponding capabilities from Vimbai.

They concern the proposed architecture. Existing working source files shall not be deleted without verified migration requirements.

### PART XXIV — FINAL ARCHITECTURAL POSITION

### 69\. Consolidated architecture

### Vimbai Domain Identity

Universal economic identity infrastructure

Subjects

Natural and legal participants

Profiles

Legal and financial identities

Identifiers

Extensible identity schemes

Attributes

Evidence-supported identity facts

Evidence

Authoritative evidence associations

Verification

Identity requirement assessment

Assurance

Quality and coverage of claims

KYC and KYB

Customer and business identity

Resolution

Matching and consolidation

Relationships

Identity and representation

Attestations

Verifiable economic claims

Authorities

Independent identity issuers

Identity exchange

Federated economic assertions

Lifecycle

Revision and reassessment

Disputes

Correction and challenge

Privacy

Identity-specific disclosure

Authoritative integration contracts

Application orchestration without competing implementations

Platform identity

Security

Access-control

Tenancy

Books

Documents

Compliance

Multimodal

Accounting

Ledger-core

Offline-sync

Database adapters

### 70\. Ultimate characteristics

Vimbai Domain Identity shall be:

Universal

Evidence-based

Privacy-first

Offline-first

Sovereign

Self-hostable

Federated

Extensible

Deterministic

Concurrent

Recoverable

Traceable

Resource-aware

Jurisdiction-aware

Database-neutral

Backward-compatible

Book-aware

Security-integrated

Independently verifiable

Long-term maintainable

### 71\. Repository verification and remaining work

| Assessment                                          | Status                             |
| --------------------------------------------------- | ---------------------------------- |
| Existing domain identity directory                  | Verified                           |
| Existing package manifest                           | Verified                           |
| Existing library entry point                        | Verified                           |
| Existing master design retrieved                    | Verified                           |
| Platform identity library boundary                  | Verified                           |
| Workspace membership                                | Verified                           |
| Proposed ownership corrections                      | Specified                          |
| Complete neighbouring implementation reconciliation | Pending                            |
| Local security contract inspection                  | Blocked by unavailable local files |
| Complete individual file-level contracts            | Pending                            |
| Machine-readable contract implementation            | Pending                            |
| Test execution                                      | Not performed                      |
| Repository modifications                            | None                               |
| D4 certification                                    | Not yet established                |

This document is a comprehensive reconciled master-design proposal based on the inspected repository and our discussions. It is not yet a completed set of individual implementation contracts or a certified D4 baseline.

The exact integration interfaces, final source-file inventory and documentation conventions must be reconciled before implementation begins.

### 72\. Final governing principle

Vimbai shall maintain one authoritative economic identity engine under:

```text
rust/crates/domains/identity/
```

It shall retain the existing package:

```text
vimbai_service_identity
```

It shall coexist with platform identity without duplicating authentication, security, compliance, documents, access-control, tenancy, accounting or ledger-core.

Domain identity establishes who participates in economic activities, what is known about them, what evidence supports that knowledge and how reliably their identity has been established.

It shall remain a specialised identity domain rather than become another general-purpose Vimbai platform.


## TRUST design upgrade: expanded master preservation

Keep the expanded Domain Identity specification and the older Identity design as separate sources. Before schema or behavior replacement, require a clause-level owner map, scoped aliases and equal-timestamp legacy tie evidence. Do not treat Identity evidence as authentication, membership or posting authority. See [repository adoption and verification](../../../../review/BATCH-118-REPOSITORY-ADOPTION.md).
