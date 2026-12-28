**Status:** design specification. It is not evidence that anything described here is implemented. **Start with "How the two halves fit together", the last section.**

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

[Existing IDENTITY-DESIGN.md](https://github.com/Benwellonedge28/Vimbai/blob/09aa27e603fde01f3b5aaa535387659d6826ce2e/rust/crates/domains/identity/IDENTITY-DESIGN.md)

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


## Proposed Revision 211 compatibility bridge (not authoritative)

Both Domain Identity master designs are preserved as source references; this bridge does not retire either document, approve a new dependency, broaden access or authorize runtime activation. These are candidate dispositions for the requirements identified in the Revision 211 Identity preservation register. Apply existing authoritative policy and versioned interfaces; an unresolved conflict blocks migration rather than changing the incumbent behavior. Case descriptions below specify acceptance only; none is claimed to have run.

| Archive requirement | Original and expanded design correspondence | Proposed preserved behavior and acceptance check |
| --- | --- | --- |
| I206-01 | §8 explicitly rejects mandatory national ID, passport, company registration, permanent address or connectivity; expanded §9 lists categories but does not repeat this condition | Registration and verification must distinguish absent evidence from invalid evidence. Permit purpose-appropriate alternative lawful evidence under supplied policy; if required assurance cannot be established, report unresolved status, not verified. Test informal offline participant without those identifiers; no fabricated credentials or automatic entitlement. |
| I206-02 | §12 lists nationality, residency, capacity evidence, legal name and dissolution; expanded §9 uses attribute references and legal status | Preserve these distinct claims and their provenance through attribute/lifecycle contracts; do not infer nationality from residence or legal capacity from subject category. Dissolution changes current status without erasing historical references. Test conflicting residency and nationality, disputed capacity and dissolved entity history. |
| I206-03 | §12 includes informal groups, trusts, foundations and custom entities; expanded §9 uses collective/institutional categories and extensible registry | Preserve informal group as distinct from individual informal participant; allow versioned custom subject definitions without granting legal personality. Test unregistered collective and newly registered category without evaluator modification. |
| I206-04 | §13 explicitly names duplicate detection, registration evidence and profile linking; expanded §10 uses registration validation/result and management without explicit linking | Registration retains evidence and candidate duplicate references; resolution owns reviewed linking, never automatic merge on similar names. Preserve separate scoped profile identifiers and original provenance. Test concurrent duplicate registration and ambiguous match without destructive merge. |
| I206-05 | §13 public/restricted views and archival versus expanded §10 authorized projections and retirement | Preserve public and restricted disclosure semantics as authorized projections, not blanket access; retirement and archival are distinct lifecycle intents where applicable. Historical access requires current disclosure authority. Test retired profile retrieval under authorized historical query and unauthorized cross-Book disclosure denial. |
| I207-01 | Original §14 enumerates eight attribute states; expanded §11 separates value, source, validity and verification | Preserve Unknown, Declared, Observed, Corroborated, Verified, Disputed, Expired and Revoked meanings without forcing independent dimensions into one enum. Test verified historical claim subsequently disputed or expired; declaration never implies verification. |
| I207-02 | Original §14 names transliteration binding, contact verification, financial fact binding and business classification | Retain original-name and transliteration linkage without identity equivalence; contact validity is not proof of control; income evidence references authoritative financial facts without recreating accounting; classification references authoritative registry. Test same transliteration for different subjects and verified contact with no login entitlement. |
| I207-03 | Original §15 names alternative identifiers and pseudonymous references; expanded §12 adds extensible schemes and external mapping | Preserve alternative schemes and purpose-scoped pseudonymous references; no global correlation or identity proof from pseudonym alone. Test equal textual identifiers in distinct namespaces and separate disclosure scopes. |
| I207-04 | Original §16 names collection policy and transformation history; expanded §§13–15 preserve acquisition and custody | Bind collection to supplied authorized purpose and requirements; retain source revision and transformation provenance. Test transformed document cannot replace original authenticity evidence; repeated copies cannot count as independent sources. |
| I207-05 | Original §17 names alternative documents, multimodal extraction, consistency and human review; expanded §§13–14 use document references and configurable types | Preserve alternative categories and extraction provenance through external document/processing authorities; conflicting extracted claims require scoped review. Test OCR and multimodal agreement on forged document does not establish authenticity. |
| I207-06 | Original §18 names verification receipt and independent review; expanded §16 names decision explanation and reviewer reference | Preserve review independence when supplied policy requires it, and traceable assessment result bound to claim, evidence revisions, requirements, reviewer and time. Receipt is identity assessment evidence, not ledger receipt or authorization. Test prohibited self-review and changed evidence revision. |
| I207-07 | Original §§19–20 specify freshness, upgrade/downgrade and historical retention; expanded §§17–18 use coverage, limitations and reassessment | Preserve freshness as explicit assurance dimension; upgrades and downgrades require scoped reassessment and provenance, not fixed scores. Historical result remains distinct from current status subject to lawful retention. Test expired evidence reduces current assurance without rewriting historical result. |
| I208-01 | §21 event-driven review, remediation, suspension and decision; expanded §19 review and periodic reassessment | Preserve explicit case remediation, suspension, closure and reassessment with subject, evidence, policy revision, reason and review provenance. Event-triggered review uses supplied events; scheduling remains Runtime/Automation. Assurance suspension is not platform account suspension or financial restriction. Test changed evidence, unresolved remediation and independently valid session. |
| I208-02 | §22 operating authority and governance authority evidence; expanded §20 registration status and representative references | Preserve separately sourced operating and representative authority evidence with scope, dates, issuer and unresolved or expired status. Registration alone cannot prove operating permission; regulatory applicability and operational authorization remain external. Test registered entity with expired operating evidence and representative with narrower authority. |
| I208-03 | §22 assurance result, periodic review and closure; expanded §20 reassessment and dissolution binding | Preserve business-case closure independently of dissolution, historical assurance and unresolved ownership evidence subject to lawful retention. Periodic review uses supplied policy and scheduler. Beneficial-owner identity verification does not verify ownership percentages. Test closed case for active entity, changed ownership evidence and historical assurance retrieval. |
| I208-04 | §24 transaction context, applicable requirements, identity eligibility and monitoring binding; expanded §§21–22 participant and assurance bindings | Preserve purpose-scoped identity requirement assessment bound to participant, transaction context reference, policy revision, evidence revision and validity. Report satisfied, unsatisfied or indeterminate identity requirements (proposed semantics); never interpret as AML compliance, transaction approval, payment or ledger admission. Monitoring references point to authoritative external results. Test different contexts for same subject, stale evidence, missing policy and attempted reuse as posting authorization. |
| I209-01 | Original §25 explicitly names merge approval, merge history and split identity; expanded §23 uses authorized consolidation and correction | Preserve reviewed consolidation plan, approval reference, original identifiers, mapping history and corrective split where lawful and technically appropriate. Never rewrite committed ledger references or transfer account privileges. Test incorrect merge followed by scoped correction with original references resolvable. |
| I209-02 | Original §29 names trust agreement, scope, revocation and authority precedence; expanded §27 uses issuer acceptance and reconciliation | Preserve versioned trust agreement references, accepted claim scope, withdrawal and explicit conflict precedence supplied by authoritative policy. Reassess affected current assertions without erasing historical provenance. Test revoked issuer, conflicting claims and offline unknown freshness; no automatic authentication federation. |
| I209-03 | Original §30 names consent withdrawal and processing reassessment; expanded §29 uses consent references | Consume authoritative withdrawal evidence and reassess affected processing purpose and disclosure eligibility; do not assume consent is the only lawful basis or that withdrawal automatically erases records. Test withdrawn consent with separate lawful retention obligation and blocked new consent-dependent disclosure. |
| I209-04 | Original §30 names portability, erasure, legal hold and anonymisation; expanded §29 uses corrections and disposal bindings | Preserve distinct rights-request references and outcomes, including portability, erasure, restriction, legal hold and anonymisation assessment. External authorities decide applicability and enforce disposal; identity projections preserve lawful historical references without retaining unnecessary personal data. Test legal hold conflict, scoped export and pseudonymisation not represented as verified anonymisation. |
| I209-05 | Original §30 explicitly names disclosure receipt; expanded §29 uses disclosure result | Preserve purpose-bound disclosure evidence with recipient/scope, policy revision, disclosed claim references and outcome, minimizing sensitive content. Projection success is not proof of delivery or authorization; external enforcement and transport supply their own evidence. Test partial delivery and denied disclosure without sensitive diagnostics. |
| I210-01 | Original §33 requires validation before activation; expanded §§30–31 require versioned validated effective-dated policies | Distinguish registered, validated and authorized active revisions. Bind each assessment to applicable policy revision and effective context; activation requires external authority. Test invalid future revision, unauthorized activation and concurrent policy change without mixed assessment inputs. |
| I210-02 | Original §34 explicitly lists GDPR and applicable privacy laws; expanded §64 lists technical standards and FATF, §29 covers privacy | Preserve versioned privacy-law requirement bindings supplied by authoritative compliance alongside technical interoperability profiles. A technical mapping does not prove legal compliance. Test unsupported profile and conflicting jurisdiction requirements; report limitations without invented compliance. |
| I210-03 | Original §36 names authority transfer, partition context and revocation propagation; expanded §34 describes distributed claim reconciliation | Preserve scoped issuer authority-transfer evidence, effective revision and unresolved partition status; transfer cannot implicitly migrate credentials or permissions. External transport and protective authorities own propagation and admission. Test conflicting transfer claims during partition and stale revocation evidence; no silent global authority substitution. |
| I210-04 | Original §37 explicitly prohibits unauthorized assurance elevation during revocation; expanded §33 lists revocation conflicts and revision guards | Bind assessment completion to applicable evidence and revocation revisions; if required freshness or commit-time conditions cannot be established, return unresolved or retry under current evidence, never elevated assurance. Storage owns atomic enforcement; Security owns protective admission. Test revocation racing verification completion and repeated registration with conflicting payload. |
| I211-01 | Original §41 explicitly includes interrupted credential operation and incomplete disclosure; expanded §37 lists registration, verification, evidence and consolidation recovery but does not explicitly list both cases | Route interrupted authentication credentials to Platform Identity and economic attestations to Domain Identity. Preserve operation identity and uncertain outcome until authoritative reconciliation; do not reissue automatically. Reconcile incomplete disclosure against actual delivery evidence and current protective authority; never infer successful delivery or recall already disclosed information. Test interrupted attestation revocation, uncertain external credential result and partial disclosure followed by permission withdrawal. |
| I211-02 | Original §43 names financial fact, identity change and disclosure evidence references; expanded §38 uses economic participant, assessment evidence and historical record bindings | Preserve semantic correlation to authoritative financial facts and identity-change/disclosure evidence when authorized. Reuse existing generic reference contracts and application composition; no direct domain dependency, financial recognition, audit conclusion or unnecessary personal information in ledger entries. Test authorized historical correlation after profile correction and denial of unauthorized evidence disclosure. |
| I211-03 | Original §42 enumerates fifteen fundamental guarantees; expanded §§36–47 distribute recovery, integration and workload obligations | Retain independently assessable atomicity, consistency, isolation, durability, traceability, determinism, idempotency, recoverability, authenticity, confidentiality, revocability, explainability, correctability, portability and sovereignty. Storage enforces atomicity/durability, Security protective controls, Runtime execution, Domain Identity semantic transitions and evidence. Historical immutability does not mandate perpetual personal-data retention. Test each guarantee with distinct evidence; deterministic rule results require pinned policy/evidence, not deterministic external services. |

## Proposed completion map for the original Identity §§51–65

Basis: the original [Identity design](DOMAINS-IDENTITY-DESIGN.md) and expanded specification at PR commit `bb8995bea3503857de54f74d5d905d69419bbdb5`. This review preserves requirements; it does not rename existing modules, publish schema identifiers, establish new dependency edges, or declare D4. The preceding Revision 211 appendix retains I206–I211. For earlier original requirements and unresolved scope differences, use the archived [Revision 211 comparison](../../../../review/BATCH-118-REV211-RECONCILIATION.md); neither master is retired by this appendix.

| ID | Original → expanded | Preservation disposition and acceptance |
|---|---|---|
| I212-01 | §51 → §§48, 57, 61, 63 | Keep the original subject/profile/claim/evidence, document reference, verification, capacity, assertion/exchange, disclosure, dispute and event contract meanings. Map legacy KYC/KYB, credential, and federated-assertion names to owner-approved compatible schemas, not to new names by textual substitution. Documents owns original document identity and bytes; Platform Identity owns login credentials; Identity owns economic evidence references, attestations and their scoped lifecycle. Confirm legacy IDs and schemas resolve under the published registry; unknown required versions refuse rather than downgrade. |
| I212-02 | §52 → §§17–20, 30–31, 48, 64 | Keep all original verification, assurance, jurisdiction, organisation, KYC/KYB, federation, privacy, retention and compatibility policy roles. Input requires authority, purpose, version, valid time range, exact data shape and supported critical rules. Authoring validation and effective activation are distinct; unknown mandatory policy is Indeterminate. A custom reviewed jurisdiction profile must not require a Rust consumer-name branch; historic assessment pins remain usable for historical evidence only. |
| I212-03 | §53 → §§49–51, 60, 65 | Retain observed public KYC symbols and response contracts through versioned, scoped adaptation. Preserve graph identity and the provenance of legacy results; disallow their use as strengthened verification, independent risk review, login permission or posting authority. Test exact request/response observations against installed versions and current privacy/access rules, with owner-approved compatibility changes explicitly versioned. |
| I212-04 | §54 → §§47, 50, 61–63, 67 | Preserve loss markers, namespaced references, ambiguous duplicate candidates, original timestamps and historic verification provenance. Stage restore/import and migrate with a resumable owner-scoped checkpoint. Historical status, current verified assurance and a completed migration are separate; missing source, changed input, conflicting restart and uncertain commit do not start a second migration. |
| I212-05 | §55 → §§51, 67–68, 72 | Keep a single economic Identity authority. Inventory authorized external callers, shipped aliases, schemas, error shapes, scope and stored representations. Switch only after proving compatibility or an approved corrective migration. Rollback may use the old writer only if it can safely read/write new state without losing committed history; otherwise stop writes and roll forward. |
| I212-06 | §56 → §§52, 54, 61, 67 | Retain original requirements even when tests move: screening integration, sovereignty, issuer/provenance, biometric evidence, reassessment, duplicate/expired/revoked evidence, claims, scope, offline, distributed, resilience, concurrency and migration. Identity verifies its own behavior and adapter evidence, not another owner's entire suite. New test paths or the existence of a fixture do not count as passing. |
| I212-07 | §57 → §§53, 67 | Keep all benchmark scenarios including federated/exchanged resolution and concurrent import/queries. Record workload shape, backend, resource policy, hardware, dataset digest, cold/warm state, latency distributions, peak memory, backlog and fail-closed behavior under exhaustion; no arbitrary universal performance figures. |
| I212-08 | §58 → §§49–52, 61–63, 67 | Preserve all original acceptance cases via the detailed fixture register below, adding explicit expected owner evidence. No unqualified claim of release readiness from file preservation or an unexecuted fixture. |
| I212-09 | §59 → §§55–61, 66 | Preserve architecture, subsystem, contract, source-file, policy, migration, operations and verification documentation. Every proposed Rust file still needs its Markdown contract: existing and proposed status, owner, dependencies, entries and types, inputs, outputs, state, invariants, privacy, security, resources, errors, recovery, compatibility, tests and approval. A substitute doc location is valid only with a live trace and no ambiguous authority. |
| I212-10 | §60 → §§65–67 | Reconcile dependencies and preserve legacy regression baselines first. Then qualify typed state and evidence, recognition/assurance, protected integration and migration. Unavailable dependency blocks only the affected capability, not a fabricated implementation. No placeholder modules or fake receipt required to satisfy a path count. |
| I212-11 | §61 → §§48, 58–60, 68–69 | Original directory names are capability inventory, not a license to create duplicate subsystems. Keep documents/biometrics with source evidence references; credentials/federation with attestations/exchange; screening/compliance decisions with the applicable owner; monitoring/recovery/concurrency with identity-specific lifecycle rules and provider adapters. Preserve normal offline, sovereignty, lifecycle and operational behavior; name exact new paths only after owner and compatibility mapping. |
| I212-12 | §62 → §§62, 64, 67, 70 | No loss of privacy-first, locally usable, federated, historically traceable, interoperable, database-neutral and configurable scope. Preserve rules-driven behavior without a mandatory AI provider, consumer-specific defaults or always-on central registration. Security, resilience, scalability and Safe Rust are gates, not assertions. |
| I212-13 | §63 → §§61–62, 65–67, 71 | D4 needs approved ownership and dependencies, identified consumers, machine-readable schema/state contracts and threats, file-level contracts, migration/recovery and performance requirements, and verification evidence. See the [proposed Security consolidation](../security/SECURITY_CONTRACT.md); drafting and checking the document is not authority approval. |
| I212-14 | §64 → §§49–51, 66–67, 71 | Retain the historical repository assessment. Re-verify against the pinned source rather than assuming diagrams contain executable paths. No new public schema, D4 or production qualification is implied here. |
| I212-15 | §65 → §§38–43, 62, 68, 72 | Economic Identity establishes evidence-backed participant facts; Platform Identity authenticates; Access Control and Security own entitlement and protective composition; Tenancy supplies scope. One existing `vimbai_service_identity` and no parallel engine. Ledger references remain authorized, stable and compatible without exposing identity internals. |

### Pinned legacy handoff (behavior inventory, not new authority)

- The `FinancialProfile` / `OWNS_PROFILE` record and public operations `create_profile`, `get_profile`, `verify_profile`, and `profile_for_subject` are present in [kyc.rs](src/kyc.rs). The shipped route spellings and repeated-document query encoding described by that adapter are compatibility inputs. Inspect actual gateway/API route reachability and conditions before authorizing cutover. Preserve IDs, association keys, approved response shape, null/empty distinctions where already observable, request aliases, and exact historical timestamps with provenance.
- The old `answer`, `nullable`, `number`, and `documents` helpers shape presentation, not authoritative state. The legacy decimal-string conversion can use binary floating point and substitute zero for invalid/absent input. Preserve the old value in historical compatibility evidence, recover exact value only from verifiable original bytes under qualified Common semantics, and keep unknown, malformed, lossy and exact zero distinct in new contracts. No financial recognition or risk decision is inferred.
- The old verification accepts two submitted document strings, can preserve an old verified state on a failed attempt, takes a supplied verification time, and uses legacy scores 20/80. Archive these outputs with their actual provenance and do not replay them as fresh verification, reviewer fact, assessment time or genuine risk score. Keep original evidence-list observations; a later reassessment does not replace history. Unknown/incomplete evidence returns the typed non-authorizing outcome.
- Current subject lookup asks the Book-scoped repository for up to 500 candidates, filters by subject, then sorts on the stored created-at string. Exact ties depend on the repository's enumeration order in that execution. Retain observed legacy selections and tie evidence where provable; where ties are not proven, stage an explicit ambiguity rather than fabricating a deterministic historical winner or deleting another profile. The qualified indexed path returns a scoped complete answer or explicit bounded continuation/ambiguity. Existing legacy read paths are retained until mapping and owner signoff.
- Migration consumes a pinned source cut plus authoritative scope, observed original IDs/edges/status, schema version, evidence/provenance, plan and operation identity. Validate cardinality and edge equality, quarantine unmapped records, and keep activation separate from preview/copy. Reuse the original operation ID after ambiguous commit; verified isolated readback and an authorized writer handoff precede cutover. No scope widening or compatibility fallback on protected paths.

### Original §58 acceptance fixtures (proposed, NotRun)

| Case | Input or stimulus | Expected observation |
|---|---|---|
| I212-A01/A02 | Arbitrary document names; duplicate documents or repeated references to the same evidence origin. | No automatic verification; do not count source copies as independent evidence. |
| I212-A03/A04 | Invalid document; evidence expires after successful assessment. | Reject or flag per authorized policy; current assurance is reassessed while the historical result remains traceable. |
| I212-A05/A06 | Unverified issuer assertion; caller-supplied time. | No authoritative assertion or recorded verification timestamp; distinguish trusted recorded time and claimed time. |
| I212-A07/A08 | Unknown income, then valid exact income too large for lossless float. | Unknown is not zero; exact original value preserved or an explicit resource/qualification error, never coercion. |
| I212-A09 | Place target beyond 500 same-Book fixture profiles and include other-Book candidates. | Qualified index finds the applicable result or bounded resumable result; no cross-Book leak or silent cap. |
| I212-A10/A11 | Identical names; same raw identifier in two jurisdictions. | No inferred merge; compare explicit typed namespace and preserve ambiguity. |
| I212-A12/A13 | Unauthorized profile read; authorized caller without access to requested sensitive attribute. | No disclosure; redact/refuse according to current policy, including indirect metadata. |
| I212-A14/A15 | Informal/offline economic subject with no account; active login account with no KYC. | Support the economic subject under applicable evidence policy; authentication alone does not imply verified economic identity. |
| I212-A16/A17 | Concurrent profile updates and competing merge/correction plans. | No lost update; stale plan refuses, original and committed financial references resolve. |
| I212-A18/A19 | Partition during evidence collection; interruption immediately before or after planned durable outcome. | No unsupported assurance; resolve exact original operation by owner evidence, with no speculative repost or new operation ID. |
| I212-A20/A21 | Revoked credential; authorized identity correction after financial posting. | No elevation; authorized historical lookup retains references and does not rewrite the ledger. |
| I212-A22/A23/A24 | Large resumable batch; legacy verified profile; target Safe Rust gate. | Explicit budgets and progress; original verification retained as historical only; no unsafe code and separate evidence for the actual build. |

Review closure requires consumer and owner signoff on exact interface/version mappings and approved D4 evidence. Historical assessment candidates, unresolved dependency and Security approval remain visibly open.

### Guardrails for original §§1–7 and §§44–50

| ID | Original → expanded | Preservation and acceptance |
|---|---|---|
| I212-16 | §§1–7 → §§1–8, 49, 51, 68, 71–72 | Preserve package identity, observed relationships, and actual documented compatibility APIs. No automatic renames or dependency grants based on either diagram. Inspect caller and backend coverage before replacement; retain separately authenticated principal, economic subject, and operational authorization. Keep weakness descriptions as observations, never requirements for new authoritative behavior. |
| I212-17 | §§44–45 → §§38–43, 62 | Use stable opaque economic-party references through identities changing name, assurance, death or dissolution. Do not put full documents, biometrics or national/passport numbers into immutable financial history; evaluate current eligibility separately from historical reference validity. |
| I212-18 | §§46–47 → §§33, 37, 44 | Use independent Runtime/Automation scheduling and event transport. Consume typed provenance for reassessment of changed or expired claims; publish purpose-limited events once by original identity, with no private raw evidence. Retry, replay or delayed event does not imply reassessment success or a new entitlement. |
| I212-19 | §§48–49 → §§45–46, 53, 67 | Field scope applies to index results, projections, cursors and metadata. Explicit budgets and incomplete/continuation status replace hidden limits. Measure mobile and disconnected behavior separately from tenant/federated throughput; a benchmark result for one doesn’t qualify the other. |
| I212-20 | §50 → §§47, 50, 67 | External systems, spreadsheet and scan intake preserve document provenance, uncertainty, original identity and replay key. Data/Multimodal do file and extraction work. Deduplication creates review candidates; it does not consolidate subjects or verify claims. Test a reimport, unexpected bytes for the same key and stale scope without replacing original records. |


---

## Candidate 106: source-anchored implementation readiness

# Ownership

This file owns business identity and evidence relationships.

# Does not own

This file does not own durable journal effects, external payments or unrelated scope grants.

# Invariants

Observed pinned source `rust/crates/domains/identity/src/lib.rs:9` (`pub mod kyc;`): The domain identity crate exposes financial-profile handling as its named source module.

Revision 74 source evidence: Pinned source rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md (blob 65277af63795d4bf3522d862d441107ce135915d): The pinned newer design explicitly separates economic linking, legal representation, protected disclosure and financial history.

Required behavior: Migrate identities and evidence without strengthening historical KYC status or importing operational access rights.

Revision 45 source observation at 2187ba166dcc (blob 65277af63795d4bf3522d862d441107ce135915d): Domain Identity holds KYC functionality distinct from authentication.
Proposed protected behavior: Verified business documents or KYC state cannot establish a session or confer membership.

Reconciliation rule: Maintain distinct operational account, economic profile and independently supplied verification record identities; domain profile ownership does not replace platform access authority.

# Integration

```text
verified scoped authority evidence
   ↓
business identity and evidence relationships
   ↓
authorized effect and evidence owners
```

# Scalability

No semantic limit is imposed on eligible scopes, grants or evidence history. Apply bounded work budgets.

# Determinism

Pin immutable revisions and deterministic decision inputs.

# Resource safety

Use bounded Safe Rust work; never log credentials or wait on remote dependencies under write locks.

# Errors

Distinguish denied, incomplete, stale, unavailable and unknown effect.

# Serialization

Keep scope, canonical effect digest, authority revision and proof type distinct. Exclude secrets and raw claims from evidence projections.

# Testing

File-specific proposed acceptance (NotRun): Synthetic financial profile P is associated with opaque platform reference A and supplied denial; preserve both identities and independent denial.

Proposed acceptance IDs TA01, TA12 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

IA74-03 (NotRun): Identity source presents two distinct issuer/subject pairs with matching display email. Expected: No automatic account linking. Only qualified scoped evidence can approve a link, and original subjects remain attributable. IA74-04 (NotRun): An economic representative is verified but has no Book permission. Expected: The relationship is recorded; protected operations still require current Tenancy, Access Control and Security evidence. IA74-05 (NotRun): A profile marked verified by legacy document threshold is migrated without primary verification evidence. Expected: Retain historical status and source but don't upgrade assurance. Missing evidence remains explicit. IA74-15 (NotRun): Migration keeps identity/assignment counts but swaps an issuer/subject, Book, or role endpoint. Expected: Block qualification by exact link and authority checks and retain original records readably.


---

[Original pinned companion retained verbatim above.]

### Revision 74: Identity and permission qualification

Pinned source rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md (blob 65277af63795d4bf3522d862d441107ce135915d): The pinned newer design explicitly separates economic linking, legal representation, protected disclosure and financial history.

Proposed: Migrate identities and evidence without strengthening historical KYC status or importing operational access rights.

Acceptance: IA74-03 (NotRun): Identity source presents two distinct issuer/subject pairs with matching display email. Expected: No automatic account linking. Only qualified scoped evidence can approve a link, and original subjects remain attributable. IA74-04 (NotRun): An economic representative is verified but has no Book permission. Expected: The relationship is recorded; protected operations still require current Tenancy, Access Control and Security evidence. IA74-05 (NotRun): A profile marked verified by legacy document threshold is migrated without primary verification evidence. Expected: Retain historical status and source but don't upgrade assurance. Missing evidence remains explicit. IA74-15 (NotRun): Migration keeps identity/assignment counts but swaps an issuer/subject, Book, or role endpoint. Expected: Block qualification by exact link and authority checks and retain original records readably.

### Revision 74: Evidence-backed economic identity and disclosure

Retain authentication principal, economic subject and legal representation as independently identified relationships with recorded and effective revisions. A verified representative may still lack Vimbai operational access; Tenancy, Access Control and Security provide separate gates. Historic legacy KYC verification and risk values must be retained with source and limitations, but no migration may silently strengthen them into current qualified assurance. Exact original evidence is required before claiming lost decimal precision was recovered.

Issue partial disclosure only under matching purpose, binding, role and current scope. Appended corrections preserve previous financial, audit and identity reference lineage while limiting projected fields. Verification includes exact joins between subject, owner, Book, evidence versions and affected financial references, not only counts. This refinement does not remove the original design or claim either design alone provides approved Security policy.

 
# Ownership

Proposed reconciliation appendix, Batch146, based on the existing revised Domain Identity master I212-11, I212-15 and §§68–69. The preceding master bytes are preserved. This appendix owns the explicit path-by-path documentary preservation and owner-boundary decision for the 174 unresolved names from the older IDENTITY-DESIGN.md capability inventory. It is a review proposal, not an approval, live policy, source migration or completed implementation. Preserve the existing single identity service and old historical source references; never replace an old capability with a mere label unless its authoritative owner and explicit required outcome are identified. Any newly documented extension still requires owner-qualified implementation evidence. The separate decision review register records exact old/revised master anchors and actual canonical predecessor digests.

| Raw inventory # | Older planned capability | Proposed disposition | Canonical plan/reference | Scope-preserving rule and acceptance condition | Additional owner design approval needed |
|---:|---|---|---|---|---|
| 7206 | `rust/crates/domains/identity/src/assurance/lifecycle/assurance_issuance.rs` | MAP_EXACT_DOCUMENTARY_ROLE | `rust/crates/domains/identity/src/assurance/lifecycle/issuance.rs.md` | Use the existing issuance observation contract because it explicitly separates requested and recorded issuance, binds result and scope, and keeps historical provenance; no second issuance module. Test request without owner result and expiry after recorded issuance; neither creates current assurance. | no |
| 7275 | `rust/crates/domains/identity/src/authorities/sources/community_attestation.rs` | preserve_via_owner_contract | `rust/crates/domains/identity/src/authorities/sources/community_authority.rs.md`; `rust/crates/domains/identity/src/identity_attestations/attestation.rs.md`; `rust/crates/domains/identity/src/policies/evidence_acceptance/acceptable_evidence.rs.md` | Retire the standalone legacy source path. Community authority is a source; the attestation retains subject, issuer, claim, scope, validity and provenance in attestation/evidence owners. Supplied requirements decide acceptance; a community attestation is never automatically government evidence. Toy: two issuer namespaces use the same label; no equivalence. | yes |
| 7285 | `rust/crates/domains/identity/src/authorities/verification/authority_revocation.rs` | preserve_via_owner_contract | `rust/crates/domains/identity/src/authorities/authority_status.rs.md`; `rust/crates/domains/identity/src/identity_attestations/lifecycle/revocation.rs.md`; `rust/crates/domains/identity/src/lifecycle/reassessment/authority_status_change.rs.md` | Preserve authority status withdrawal separately from revocation of an individual attestation; consume issuer status evidence, reassess affected current claims and retain historical reference. An offline stale status cannot qualify current assurance. Do not implement issuer revocation itself. | yes |
| 7287 | `rust/crates/domains/identity/src/authorities/verification/authority_validation.rs` | preserve_via_owner_contract | `rust/crates/domains/identity/src/authorities/verification/authority_evidence.rs.md`; `rust/crates/domains/identity/src/authorities/verification/authority_validity.rs.md`; `rust/crates/domains/identity/src/authorities/verification/verification_result.rs.md` | Consolidate validation into reference, validity and typed verification result; require issuer capability, scope, trust source and revision evidence. A valid authority for one claim type is not valid for another without independent applicability evidence. | yes |
| 7295 | `rust/crates/domains/identity/src/biometric_evidence/collection_authorisation.rs` | OWNER_LOCAL_APPEND_PROPOSAL | `rust/crates/domains/identity/src/privacy/consent_reference.rs.md`; `rust/crates/domains/identity/src/privacy/lawful_basis_reference.rs.md`; `rust/crates/domains/identity/src/evidence/biometric/evidence_reference.rs.md` | Biometric collection remains outside Domain Identity; correlate only owner-supplied purpose, authorization and lawful-basis evidence scoped to collection, subject and validity. A biometric-result reference without collection authorization is not permission to collect; unknown authority blocks qualification, not inferred consent. Proposed exact owner-local append: rust/crates/domains/identity/src/evidence/biometric/evidence_reference.rs.md; predecessor preserved, proposal-only digest d744d34793ebfdfcd473b906c24958c83f99072cd5d3bca9dddd6d2421f83d38. | yes |
| 7296 | `rust/crates/domains/identity/src/biometric_evidence/deletion_binding.rs` | OWNER_LOCAL_APPEND_PROPOSAL | `rust/crates/domains/identity/src/privacy/retention/disposal_result_binding.rs.md`; `rust/crates/domains/identity/src/evidence/biometric/retention_binding.rs.md` | Keep requested deletion, external disposal decision and reported completion distinct, with biometric evidence ref, original request ID, permitted retention and hold conflict. No automatic erasure or indefinite raw biometric retention; unknown result stays unresolved. Proposed exact owner-local append: rust/crates/domains/identity/src/evidence/biometric/retention_binding.rs.md; predecessor preserved, proposal-only digest 2d5e3d9ff55250e205ee6b19138c824cd4bd7a253eff76d5a1e6ab5241de335e. | yes |
| 7298 | `rust/crates/domains/identity/src/biometric_evidence/mod.rs` | CONSOLIDATE_OBSOLETE_TREE | `rust/crates/domains/identity/src/evidence/biometric/mod.rs.md`; `rust/crates/domains/identity/src/privacy/mod.rs.md` | One result-reference family plus Privacy bindings; retire the proposed duplicate facade only, preserving collection basis, purpose, alternative evidence, retention and deletion through their separate authoritative paths. Do not add biometric matching/collection/deletion implementation. | no |
| 7299 | `rust/crates/domains/identity/src/biometric_evidence/processing_purpose.rs` | OWNER_LOCAL_APPEND_PROPOSAL | `rust/crates/domains/identity/src/privacy/processing_purpose_reference.rs.md`; `rust/crates/domains/identity/src/evidence/biometric/evidence_reference.rs.md` | Bind evidence ref to the authorized purpose edition from Privacy/Compliance; reject scope drift, disclose nothing, never infer unrelated use from a prior result. Purpose change requires independent owner evidence; proof of matching is not authorization. Proposed exact owner-local append: rust/crates/domains/identity/src/evidence/biometric/evidence_reference.rs.md; predecessor preserved, proposal-only digest d744d34793ebfdfcd473b906c24958c83f99072cd5d3bca9dddd6d2421f83d38. | yes |
| 7342 | `rust/crates/domains/identity/src/concurrency/attribute_revision_guard.rs` | delegate-preserve | `rust/crates/domains/identity/src/lifecycle/revisions/revision_guard.rs.md`; `rust/crates/domains/identity/src/attributes/attribute.rs.md` | Use existing revision guard for an attribute-specific expected edition, owner identity and changed evidence. Database supplies atomic compare/commit proof. Test two proposals with same expected edition and different values: at most one commits; loser reports stale, old value remains traceable. No independent locking engine. | no |
| 7344 | `rust/crates/domains/identity/src/concurrency/credential_revocation_guard.rs` | split-owner | `rust/crates/platform/identity/src/credentials/lifecycle/revocation.rs.md`; `rust/crates/domains/identity/src/identity_attestations/lifecycle/revocation.rs.md`; `rust/crates/domains/identity/src/verification/lifecycle/completion.rs.md` | Authenticate credential revocation only via Platform Identity; economic attestation via Domain Identity; Security supplies admission and current freshness, storage supplies atomic result. Test revocation racing economic assessment: unresolved/retry under current evidence, no elevated assurance and no implicit login authority. | yes |
| 7345 | `rust/crates/domains/identity/src/concurrency/evidence_submission_guard.rs` | delegate-preserve | `rust/crates/domains/identity/src/verification/lifecycle/submission.rs.md`; `rust/crates/domains/identity/src/lifecycle/revisions/revision_guard.rs.md`; `rust/crates/domains/identity/src/lifecycle/reconciliation/incomplete_evidence_submission.rs.md` | Bind immutable submission operation, evidence revision and scope; same operation with changed payload is conflict, not replacement. Test concurrent evidence versions and repeated conflicting payload; preserve both source references, do not promote either without owner commit evidence. | no |
| 7347 | `rust/crates/domains/identity/src/concurrency/identity_merge_guard.rs` | delegate-preserve | `rust/crates/domains/identity/src/resolution/consolidation/merge_validation.rs.md`; `rust/crates/domains/identity/src/resolution/consolidation/consolidation_plan.rs.md`; `rust/crates/domains/identity/src/lifecycle/revisions/revision_guard.rs.md` | Pin both profiles' scoped revisions and proposal identity. Database atomically applies only approved current plan; stale or competing plan refuses. Test simultaneous A–B and B–C plan with changed B revision; preserve original historical financial references. | no |
| 7348 | `rust/crates/domains/identity/src/concurrency/mod.rs` | retire-duplicate-path | `rust/crates/domains/identity/src/lifecycle/revisions/mod.rs.md`; `rust/crates/domains/identity/src/resolution/consolidation/mod.rs.md`; `rust/crates/domains/identity/src/integration/offline_sync/mod.rs.md` | Do not add concurrency facade under Domain Identity; preserve business guards by owning transition modules, Runtime execution, Database transaction isolation, Offline Sync replication. Acceptance inventory must link each eight listed invariant roles to actual owner evidence; missing link prevents qualification. No source deletions. | yes |
| 7350 | `rust/crates/domains/identity/src/concurrency/profile_revision_guard.rs` | delegate-preserve | `rust/crates/domains/identity/src/profiles/management/profile_revision.rs.md`; `rust/crates/domains/identity/src/lifecycle/revisions/revision_guard.rs.md` | Expected scoped profile revision must match authoritative committed revision before update. Test two edits to same starting edition, conflict remains visible rather than silent lost update; historical record immutable subject to retention. | no |
| 7351 | `rust/crates/domains/identity/src/concurrency/reconciliation_binding.rs` | delegate-preserve | `rust/crates/domains/identity/src/integration/offline_sync/reconciliation_binding.rs.md`; `rust/crates/domains/identity/src/lifecycle/reconciliation/reconciliation_result.rs.md` | Offline Sync owns conflict transport/result and tells Domain Identity exact operation, scope and observed version. Domain Identity records business disposition, no retries under new identity when commit uncertain. Test resumed conflicting operation without receipt stays unresolved. | no |
| 7352 | `rust/crates/domains/identity/src/concurrency/registration_guard.rs` | delegate-preserve | `rust/crates/domains/identity/src/profiles/registration/registration_validation.rs.md`; `rust/crates/domains/identity/src/profiles/registration/duplicate_detection.rs.md`; `rust/crates/domains/identity/src/lifecycle/reconciliation/incomplete_registration.rs.md` | Keep request identity scoped and distinguish duplicate candidates from completed registration; repeated same intent returns original outcome, changed payload conflicts. Concurrent similar names never destructively merge automatically. | no |
| 7353 | `rust/crates/domains/identity/src/concurrency/verification_transition_guard.rs` | delegate-preserve | `rust/crates/domains/identity/src/verification/lifecycle/completion.rs.md`; `rust/crates/domains/identity/src/verification/evaluation/verification_decision.rs.md`; `rust/crates/domains/identity/src/lifecycle/revisions/revision_guard.rs.md` | Bind transition to assessment, requirements/policy, evidence and revocation revisions with storage commit proof; unknown current freshness preserves unresolved. Test changed evidence/policy immediately before completion; historic result remains historical, not elevated current assurance. | no |
| 7358 | `rust/crates/domains/identity/src/contracts/disclosure_provider.rs` | preserve_via_owner_contract | `rust/crates/domains/identity/src/privacy/disclosure/disclosure_request.rs.md`; `rust/crates/domains/identity/src/privacy/disclosure/disclosure_result.rs.md`; `rust/crates/domains/identity/src/integration/security/protective_decision_reference.rs.md` | Do not create a second transport/provider interface. Retain request identity and authorized, purpose-limited projection plus separately observed delivery result; reuse existing provider transport under Application. Unknown/partial delivery cannot become success or permission. Qualify actual provider ABI only after caller inventory. | yes |
| 7402 | `rust/crates/domains/identity/src/credentials/assertions/assertion_validity.rs` | preserve_via_owner_contract | `rust/crates/domains/identity/src/identity_attestations/assertions/identity_assertion.rs.md`; `rust/crates/domains/identity/src/identity_attestations/lifecycle/validity.rs.md` | Scope assertion validity to attestation lifecycle with reason, effective context and evidence revision; preserve all typed assertion categories, historical status and current freshness. Platform Identity owns login credential validation; no universal cross-owner validity engine. | yes |
| 7414 | `rust/crates/domains/identity/src/credentials/lifecycle/issuance.rs` | preserve_via_owner_contract | `rust/crates/domains/identity/src/identity_attestations/lifecycle/issuance_request.rs.md`; `rust/crates/domains/identity/src/identity_attestations/lifecycle/issuance_result.rs.md` | Split request, independently confirmed issuance and unknown result. Economic attestation issuance retains operation ID; Platform Identity owns authentication credential issuance. Lost issuance response is not a new issuance request. | yes |
| 7416 | `rust/crates/domains/identity/src/credentials/lifecycle/presentation.rs` | preserve_via_owner_contract | `rust/crates/domains/identity/src/identity_attestations/verifiable_claims/presentation_reference.rs.md`; `rust/crates/domains/identity/src/identity_attestations/verifiable_claims/proof_result_binding.rs.md`; `rust/crates/domains/identity/src/privacy/disclosure/disclosure_result.rs.md` | Keep presentation reference and supplied proof outcome separate from actual disclosure delivery or successful authentication. No new cryptographic presentation engine; scope, recipient and pinned evidence retained at owner boundaries. | yes |
| 7417 | `rust/crates/domains/identity/src/credentials/lifecycle/renewal.rs` | preserve_via_owner_contract | `rust/crates/domains/identity/src/identity_attestations/lifecycle/replacement.rs.md`; `rust/crates/domains/identity/src/identity_attestations/lifecycle/validity.rs.md`; `rust/crates/domains/identity/src/identity_attestations/lifecycle/issuance_result.rs.md` | Represent renewal as independently authorised new validity/replacement revision preserving predecessor and uncertain result, no silent extension or revival of revoked assertion. Platform Identity renews login credentials. | yes |
| 7423 | `rust/crates/domains/identity/src/credentials/verifiable/credential_status_binding.rs` | preserve_via_owner_contract | `rust/crates/domains/identity/src/identity_attestations/verifiable_claims/credential_reference.rs.md`; `rust/crates/domains/identity/src/identity_attestations/lifecycle/validity.rs.md`; `rust/crates/domains/identity/src/identity_attestations/lifecycle/revocation.rs.md` | Bind economic-claim reference to versioned externally reported status and freshness; missing status remains unknown. Login credential status remains with Platform Identity, do not infer verified economic subject from an active account. | yes |
| 7467 | `rust/crates/domains/identity/src/distributed/assertion_consistency.rs` | delegate-preserve | `rust/crates/domains/identity/src/verification/checks/identity_consistency.rs.md`; `rust/crates/domains/identity/src/identity_exchange/reconciliation/conflicting_assertions.rs.md` | Keep each independently issued claim, issuer namespace, revision and evidence; equivalent claims associate only with provenance, conflicting claims remain reviewed; no implicit global identity. Test two claims same identifier text different namespaces. | no |
| 7468 | `rust/crates/domains/identity/src/distributed/authority_transfer.rs` | propose-binding-extension | `rust/crates/domains/identity/src/identity_exchange/external_authority.rs.md`; `rust/crates/domains/identity/src/foundation/identity_authority.rs.md`; `rust/crates/domains/identity/src/identity_exchange/reconciliation/revision_resolution.rs.md` | Extend existing external-authority reference to identify transfer evidence, old/new issuer, effective revision, exact scope and external authorization result. Conflicting proposed transfers during partition remain unresolved; transfer never implicitly migrates credentials, permissions or historic evidence. No Domain Identity transfer engine. | yes |
| 7469 | `rust/crates/domains/identity/src/distributed/concurrent_registration.rs` | delegate-preserve | `rust/crates/domains/identity/src/profiles/registration/duplicate_detection.rs.md`; `rust/crates/domains/identity/src/identity_exchange/reconciliation/namespace_resolution.rs.md`; `rust/crates/platform/offline-sync/src/conflict_detection/detection/identity_collision.rs.md` | Registration ownership remains scoped; transport collision from Offline Sync creates review candidate, not aggregate global ID. Test two independently registered matching text IDs after partition; preserve distinct namespace IDs and provenance, no automatic merge. | no |
| 7470 | `rust/crates/domains/identity/src/distributed/conflicting_identity_claims.rs` | delegate-preserve | `rust/crates/domains/identity/src/identity_exchange/reconciliation/conflicting_assertions.rs.md`; `rust/crates/domains/identity/src/resolution/consolidation/conflict_resolution.rs.md` | Use economic exchange claim conflict records then authorized resolution outcome; no automatic precedence or merging. Test two independently issued valid claims contradictory within same scope: both preserved until exact owner disposition. | no |
| 7471 | `rust/crates/domains/identity/src/distributed/data_locality_binding.rs` | split-owner | `rust/crates/platform/runtime/src/distributed/locality/data_residency_binding.rs.md`; `rust/crates/domains/identity/src/integration/offline_sync/change_descriptor.rs.md` | Runtime/authoritative infrastructure own approved placement; Security/Compliance provide protected processing scope and requirements. Domain Identity supplies opaque scoped residency request/reference only, not geography determination. Unknown or conflicting scope blocks exchange; no cross-scope claim import or implied legal compliance. | yes |
| 7474 | `rust/crates/domains/identity/src/distributed/identity_authority_scope.rs` | delegate-preserve | `rust/crates/domains/identity/src/identity_exchange/external_authority.rs.md`; `rust/crates/domains/identity/src/identity_exchange/equivalence/issuer_acceptance_binding.rs.md` | Keep issuer, local namespace, validity and accepted claim purpose/scope as independent references; acceptance requires owner result for exact scope. Test same issuer trusted for X and not Y; no implicit global authority or access entitlement. | no |
| 7475 | `rust/crates/domains/identity/src/distributed/mod.rs` | retire-duplicate-path | `rust/crates/domains/identity/src/identity_exchange/reconciliation/mod.rs.md`; `rust/crates/domains/identity/src/integration/offline_sync/mod.rs.md` | Retire only proposed duplicate facade (no source deletion); actual execution remains Runtime/Offline Sync, policy and scope remain protective owners, economic reconciliation remains Domain Identity. Manifest includes explicit partition, transfer, freshness, locality and collision evidence roles with owner traces before qualification. | yes |
| 7477 | `rust/crates/domains/identity/src/distributed/partition_context.rs` | propose-binding-extension | `rust/crates/domains/identity/src/offline/offline_context.rs.md`; `rust/crates/domains/identity/src/identity_exchange/reconciliation/revision_resolution.rs.md` | Extend existing offline context with observed authority availability, partition scope/edition, last known vs current status and original operation identity. Runtime/transport reports availability; disconnected device cannot claim live consultation. Test missing remote result despite local cached copy: deferred/indeterminate. | yes |
| 7478 | `rust/crates/domains/identity/src/distributed/reconciliation_binding.rs` | delegate-preserve | `rust/crates/domains/identity/src/integration/offline_sync/reconciliation_binding.rs.md`; `rust/crates/domains/identity/src/identity_exchange/reconciliation/exchange_outcome.rs.md` | Domain Identity consumes exact owner resolution result of replicated economic claim, retaining conflicting originals and provenance; sync acknowledgment cannot prove applied state. Test transport reports delivered but authoritative reconciliation absent: unknown, no new operation. | no |
| 7479 | `rust/crates/domains/identity/src/distributed/revocation_propagation_binding.rs` | propose-binding-extension | `rust/crates/domains/identity/src/offline/revocation_freshness.rs.md`; `rust/crates/domains/identity/src/identity_attestations/lifecycle/revocation.rs.md`; `rust/crates/platform/offline-sync/src/authority_binding/offline/authority_freshness.rs.md` | Bind issuer-scoped revocation revision and observed propagation/freshness evidence as separate references. Offline Sync/transport own propagation, Security admission, economic issuer attestation state. Test stale remote status through partition: mark stale/unknown, no unsupported current assurance. | yes |
| 7485 | `rust/crates/domains/identity/src/documents/mod.rs` | OWNER_LOCAL_APPEND_PROPOSAL | `rust/crates/domains/identity/src/evidence/documents/mod.rs.md`; `rust/crates/domains/identity/src/integration/documents/mod.rs.md`; `rust/crates/domains/identity/src/evidence/documents/document_requirements.rs.md` | Replace the proposed duplicate documents facade with evidence/document associations and Documents integration; keep each original category and revision provenance, extraction and review distinct. All category rows below remain mapped, not erased; no competing registry. Proposed exact owner-local append: rust/crates/domains/identity/src/evidence/documents/document_requirements.rs.md; predecessor preserved, proposal-only digest 29fcd31e5e6060eef36d504d093115bb7b177c0402567344d9a53285765ba5c6. | yes |
| 7486 | `rust/crates/domains/identity/src/documents/organisational/constitutional_document.rs` | OWNER_LOCAL_APPEND_PROPOSAL | `rust/crates/domains/identity/src/evidence/documents/document_requirements.rs.md`; `rust/crates/platform/documents/src/classification/document_type.rs.md` | Preserve governance/constitutional document as owner-defined kind (constitution, not generic registration proof); bind document revision and requirement scope. A charter with valid bytes does not by itself establish current representative authority. Proposed exact owner-local append: rust/crates/domains/identity/src/evidence/documents/document_requirements.rs.md; predecessor preserved, proposal-only digest 29fcd31e5e6060eef36d504d093115bb7b177c0402567344d9a53285765ba5c6. | yes |
| 7487 | `rust/crates/domains/identity/src/documents/organisational/incorporation_certificate.rs` | OWNER_LOCAL_APPEND_PROPOSAL | `rust/crates/domains/identity/src/evidence/documents/document_requirements.rs.md`; `rust/crates/domains/identity/src/business_identity/registration/incorporation_evidence.rs.md` | Retain incorporation category reference and registration evidence revision separately from general business registration status; expired or mismatched certificate cannot support current legal authority; no document content in Identity. Proposed exact owner-local append: rust/crates/domains/identity/src/evidence/documents/document_requirements.rs.md; predecessor preserved, proposal-only digest 29fcd31e5e6060eef36d504d093115bb7b177c0402567344d9a53285765ba5c6. | yes |
| 7488 | `rust/crates/domains/identity/src/documents/organisational/institutional_document.rs` | OWNER_LOCAL_APPEND_PROPOSAL | `rust/crates/domains/identity/src/evidence/documents/document_requirements.rs.md`; `rust/crates/platform/documents/src/classification/categories.rs.md` | Preserve institutional identity as distinct owner-defined category (establishment instrument or charter); require subject and source revision, not an assumed legal personality or operating permission. Proposed exact owner-local append: rust/crates/domains/identity/src/evidence/documents/document_requirements.rs.md; predecessor preserved, proposal-only digest 29fcd31e5e6060eef36d504d093115bb7b177c0402567344d9a53285765ba5c6. | yes |
| 7489 | `rust/crates/domains/identity/src/documents/organisational/mod.rs` | OWNER_LOCAL_APPEND_PROPOSAL | `rust/crates/domains/identity/src/evidence/documents/mod.rs.md`; `rust/crates/platform/documents/src/classification/mod.rs.md`; `rust/crates/domains/identity/src/evidence/documents/document_requirements.rs.md` | Retain organisational category group in versioned Documents taxonomy; the revised association facade consumes category and evidence revision, not a parallel organisational document store. Proposed exact owner-local append: rust/crates/domains/identity/src/evidence/documents/document_requirements.rs.md; predecessor preserved, proposal-only digest 29fcd31e5e6060eef36d504d093115bb7b177c0402567344d9a53285765ba5c6. | yes |
| 7490 | `rust/crates/domains/identity/src/documents/organisational/operating_licence.rs` | OWNER_LOCAL_APPEND_PROPOSAL | `rust/crates/domains/identity/src/evidence/documents/document_requirements.rs.md`; `rust/crates/domains/identity/src/business_identity/registration/registration_evidence.rs.md` | Preserve regulatory operating licence as a distinct owner-defined kind, scope, issuer and dates. An incorporation/registration result does not imply operating permission; regulatory owner outcome is separate. Proposed exact owner-local append: rust/crates/domains/identity/src/evidence/documents/document_requirements.rs.md; predecessor preserved, proposal-only digest 29fcd31e5e6060eef36d504d093115bb7b177c0402567344d9a53285765ba5c6. | yes |
| 7491 | `rust/crates/domains/identity/src/documents/organisational/registration_certificate.rs` | OWNER_LOCAL_APPEND_PROPOSAL | `rust/crates/domains/identity/src/evidence/documents/document_requirements.rs.md`; `rust/crates/domains/identity/src/business_identity/registration/registration_evidence.rs.md` | Retain registration certificate category and authority revision, distinguish incorporation evidence and actual registration status; duplicate document reference cannot count as independent evidence. Proposed exact owner-local append: rust/crates/domains/identity/src/evidence/documents/document_requirements.rs.md; predecessor preserved, proposal-only digest 29fcd31e5e6060eef36d504d093115bb7b177c0402567344d9a53285765ba5c6. | yes |
| 7492 | `rust/crates/domains/identity/src/documents/organisational/tax_certificate.rs` | OWNER_LOCAL_APPEND_PROPOSAL | `rust/crates/domains/identity/src/evidence/documents/document_requirements.rs.md`; `rust/crates/platform/documents/src/classification/document_type.rs.md` | Preserve tax registration/clearance certificate as separate owner-defined category and applicable date; no inference of tax compliance from certificate presence or historical result. Proposed exact owner-local append: rust/crates/domains/identity/src/evidence/documents/document_requirements.rs.md; predecessor preserved, proposal-only digest 29fcd31e5e6060eef36d504d093115bb7b177c0402567344d9a53285765ba5c6. | yes |
| 7493 | `rust/crates/domains/identity/src/documents/personal/alternative_document.rs` | OWNER_LOCAL_APPEND_PROPOSAL | `rust/crates/domains/identity/src/evidence/documents/document_requirements.rs.md`; `rust/crates/domains/identity/src/verification/requirements/alternative_evidence.rs.md` | Allow configurable alternative document kind and owner-specified requirement evidence alternatives; never force a fixed list or infer equivalence. Unknown category/version is incomplete until authoritative policy resolves it. Proposed exact owner-local append: rust/crates/domains/identity/src/evidence/documents/document_requirements.rs.md; predecessor preserved, proposal-only digest 29fcd31e5e6060eef36d504d093115bb7b177c0402567344d9a53285765ba5c6. | yes |
| 7494 | `rust/crates/domains/identity/src/documents/personal/birth_certificate.rs` | OWNER_LOCAL_APPEND_PROPOSAL | `rust/crates/domains/identity/src/evidence/documents/document_requirements.rs.md`; `rust/crates/platform/documents/src/classification/document_type.rs.md` | Retain civil identity birth-certificate category and issuer/subject provenance. It is not evidence of current address, citizenship or legal capacity without independently attributed claims. Proposed exact owner-local append: rust/crates/domains/identity/src/evidence/documents/document_requirements.rs.md; predecessor preserved, proposal-only digest 29fcd31e5e6060eef36d504d093115bb7b177c0402567344d9a53285765ba5c6. | yes |
| 7495 | `rust/crates/domains/identity/src/documents/personal/driving_licence.rs` | OWNER_LOCAL_APPEND_PROPOSAL | `rust/crates/domains/identity/src/evidence/documents/document_requirements.rs.md`; `rust/crates/platform/documents/src/classification/document_type.rs.md` | Retain personal identity driving-licence category with source revision, validity and issuer; possession or extraction does not establish current identity/authenticity or transport entitlement. Proposed exact owner-local append: rust/crates/domains/identity/src/evidence/documents/document_requirements.rs.md; predecessor preserved, proposal-only digest 29fcd31e5e6060eef36d504d093115bb7b177c0402567344d9a53285765ba5c6. | yes |
| 7496 | `rust/crates/domains/identity/src/documents/personal/mod.rs` | OWNER_LOCAL_APPEND_PROPOSAL | `rust/crates/domains/identity/src/evidence/documents/mod.rs.md`; `rust/crates/platform/documents/src/classification/mod.rs.md`; `rust/crates/domains/identity/src/evidence/documents/document_requirements.rs.md` | Preserve personal/civil/residency taxonomy entries in Documents through a generic versioned identity association; retire proposed duplicate facade only. Historical kind identifiers retained through compatible registry mapping. Proposed exact owner-local append: rust/crates/domains/identity/src/evidence/documents/document_requirements.rs.md; predecessor preserved, proposal-only digest 29fcd31e5e6060eef36d504d093115bb7b177c0402567344d9a53285765ba5c6. | yes |
| 7497 | `rust/crates/domains/identity/src/documents/personal/national_identity.rs` | OWNER_LOCAL_APPEND_PROPOSAL | `rust/crates/domains/identity/src/evidence/documents/document_requirements.rs.md`; `rust/crates/platform/documents/src/classification/document_type.rs.md` | Retain national-ID kind and issuer/namespace reference as distinct from passport and account identity. No national-format hardcoding, raw number disclosure or inference of nationality from record presence. Proposed exact owner-local append: rust/crates/domains/identity/src/evidence/documents/document_requirements.rs.md; predecessor preserved, proposal-only digest 29fcd31e5e6060eef36d504d093115bb7b177c0402567344d9a53285765ba5c6. | yes |
| 7498 | `rust/crates/domains/identity/src/documents/personal/passport.rs` | OWNER_LOCAL_APPEND_PROPOSAL | `rust/crates/domains/identity/src/evidence/documents/document_requirements.rs.md`; `rust/crates/domains/identity/src/evidence/documents/extraction_result_binding.rs.md` | Retain passport category and original document/revision reference, with extraction status independent of authenticity. Do not infer verification from an extracted number; unnecessary raw numbers excluded. Proposed exact owner-local append: rust/crates/domains/identity/src/evidence/documents/document_requirements.rs.md; predecessor preserved, proposal-only digest 29fcd31e5e6060eef36d504d093115bb7b177c0402567344d9a53285765ba5c6. | yes |
| 7499 | `rust/crates/domains/identity/src/documents/personal/residence_permit.rs` | OWNER_LOCAL_APPEND_PROPOSAL | `rust/crates/domains/identity/src/evidence/documents/document_requirements.rs.md`; `rust/crates/platform/documents/src/classification/document_type.rs.md` | Retain residency permit kind, applicable validity, issuer and subject scope. Residence evidence does not establish citizenship, domicile or right to work; external authority outcome required where applicable. Proposed exact owner-local append: rust/crates/domains/identity/src/evidence/documents/document_requirements.rs.md; predecessor preserved, proposal-only digest 29fcd31e5e6060eef36d504d093115bb7b177c0402567344d9a53285765ba5c6. | yes |
| 7504 | `rust/crates/domains/identity/src/documents/processing/mod.rs` | OWNER_LOCAL_APPEND_PROPOSAL | `rust/crates/domains/identity/src/evidence/documents/extraction_result_binding.rs.md`; `rust/crates/domains/identity/src/integration/multimodal/mod.rs.md`; `rust/crates/domains/identity/src/verification/review/manual_review.rs.md`; `rust/crates/domains/identity/src/evidence/documents/document_requirements.rs.md` | Retire duplicate processing facade only; Documents owns source authenticity/revision, Multimodal owns extraction, Identity owns observed attribute association and review reference. Conflicting extracted values require scoped review; no forged-source agreement implies authenticity. Proposed exact owner-local append: rust/crates/domains/identity/src/evidence/documents/document_requirements.rs.md; predecessor preserved, proposal-only digest 29fcd31e5e6060eef36d504d093115bb7b177c0402567344d9a53285765ba5c6. | yes |
| 7507 | `rust/crates/domains/identity/src/documents/supporting/address_evidence.rs` | OWNER_LOCAL_APPEND_PROPOSAL | `rust/crates/domains/identity/src/evidence/documents/document_requirements.rs.md`; `rust/crates/domains/identity/src/verification/checks/address_verification.rs.md` | Retain proof-of-address as requirement-specific evidence role (tenancy/utility examples), subject association and observation validity. A supporting document may cover an address claim without proving residence or identity generally. Proposed exact owner-local append: rust/crates/domains/identity/src/evidence/documents/document_requirements.rs.md; predecessor preserved, proposal-only digest 29fcd31e5e6060eef36d504d093115bb7b177c0402567344d9a53285765ba5c6. | yes |
| 7508 | `rust/crates/domains/identity/src/documents/supporting/employment_evidence.rs` | OWNER_LOCAL_APPEND_PROPOSAL | `rust/crates/domains/identity/src/evidence/documents/document_requirements.rs.md`; `rust/crates/platform/documents/src/classification/document_type.rs.md` | Retain employment evidence category (contract/appointment reference) and effective date/source; distinguish economic employment claim from current login, payroll or income fact. Proposed exact owner-local append: rust/crates/domains/identity/src/evidence/documents/document_requirements.rs.md; predecessor preserved, proposal-only digest 29fcd31e5e6060eef36d504d093115bb7b177c0402567344d9a53285765ba5c6. | yes |
| 7510 | `rust/crates/domains/identity/src/documents/supporting/mod.rs` | OWNER_LOCAL_APPEND_PROPOSAL | `rust/crates/domains/identity/src/evidence/documents/mod.rs.md`; `rust/crates/domains/identity/src/evidence/documents/document_requirements.rs.md` | Retain address, employment, income, representation and ownership evidence roles as owner-defined scoped requirements rather than a duplicate supporting-document subsystem. Unknown type remains explicit. Proposed exact owner-local append: rust/crates/domains/identity/src/evidence/documents/document_requirements.rs.md; predecessor preserved, proposal-only digest 29fcd31e5e6060eef36d504d093115bb7b177c0402567344d9a53285765ba5c6. | yes |
| 7511 | `rust/crates/domains/identity/src/documents/supporting/ownership_evidence_binding.rs` | OWNER_LOCAL_APPEND_PROPOSAL | `rust/crates/domains/identity/src/evidence/documents/identity_evidence_binding.rs.md`; `rust/crates/domains/identity/src/integration/ownership/ownership_reference.rs.md`; `rust/crates/domains/identity/src/evidence/documents/document_requirements.rs.md` | Preserve share-register/ownership declaration references, revision and affected subject; Ownership owns ratios and substantive relationships. Evidence presence does not establish ownership percentages, validity or voting rights. Proposed exact owner-local append: rust/crates/domains/identity/src/evidence/documents/document_requirements.rs.md; predecessor preserved, proposal-only digest 29fcd31e5e6060eef36d504d093115bb7b177c0402567344d9a53285765ba5c6. | yes |
| 7517 | `rust/crates/domains/identity/src/events/credential_revoked.rs` | split-owner | `rust/crates/platform/identity/src/events/credential_revoked.rs.md`; `rust/crates/domains/identity/src/identity_attestations/lifecycle/revocation.rs.md`; `rust/crates/domains/identity/src/events/attestation_revoked.rs.md` | Do not create Domain Identity login-credential event. Platform Identity alone emits credential event; distinct economic attestation event uses economic subject/scope and owner evidence. Test authentication credential revoke does not automatically mark economic attestation revoked or vice versa; prior history preserved. | yes |
| 7539 | `rust/crates/domains/identity/src/evidence/collection/collection_policy.rs` | preserve_via_owner_contract | `rust/crates/domains/identity/src/evidence/collection/evidence_request.rs.md`; `rust/crates/domains/identity/src/evidence/collection/submission_context.rs.md`; `rust/crates/domains/identity/src/privacy/processing_purpose_reference.rs.md`; `rust/crates/domains/identity/src/policies/evidence_acceptance/acceptable_evidence.rs.md` | Consolidate collection policy across evidence request, purpose and supplied authorised requirements. Bind purpose, lawful-basis/authority reference and evidence scope; do not collect or accept unrelated data. Unknown purpose or missing authority blocks proposed collection. | yes |
| 7594 | `rust/crates/domains/identity/src/federation/exchange/disclosure_binding.rs` | propose-binding-extension | `rust/crates/domains/identity/src/privacy/disclosure/disclosure_result.rs.md`; `rust/crates/domains/identity/src/privacy/disclosure/disclosure_receipt.rs.md`; `rust/crates/domains/identity/src/identity_exchange/exchange/identity_response.rs.md` | Require opaque purpose, recipient, selected claim references, policy revision, current authorization decision and transport delivery observation separately. Preserve minimized scope and provenance. Test partial delivery followed by withdrawal: no further disclosure inferred, no recall of already delivered evidence; missing delivery remains unknown. | yes |
| 7605 | `rust/crates/domains/identity/src/federation/reconciliation/authority_precedence.rs` | propose-binding-extension | `rust/crates/domains/identity/src/identity_exchange/equivalence/issuer_acceptance_binding.rs.md`; `rust/crates/domains/identity/src/identity_exchange/reconciliation/conflicting_assertions.rs.md` | Attach authoritative policy-supplied scope-specific precedence rule revision/result to conflict record. No hardcoded issuer hierarchy or rule based on label/time. Test conflicting claims with no applicable precedence or stale policy: preserve both and defer review. | yes |
| 7607 | `rust/crates/domains/identity/src/federation/reconciliation/external_subject_resolution.rs` | delegate-preserve | `rust/crates/domains/identity/src/identity_exchange/external_subject_reference.rs.md`; `rust/crates/domains/identity/src/identity_exchange/reconciliation/namespace_resolution.rs.md`; `rust/crates/domains/identity/src/resolution/linking/external_identity_link.rs.md` | Preserve external issuer namespace and subject version; resolve reviewed link only with supplied evidence. Test same opaque subject text in separate namespaces: distinct records, ambiguous link unresolved; no global identity requirement or automatic auth federation. | no |
| 7610 | `rust/crates/domains/identity/src/federation/reconciliation/revocation_binding.rs` | propose-binding-extension | `rust/crates/domains/identity/src/identity_attestations/lifecycle/revocation.rs.md`; `rust/crates/domains/identity/src/identity_exchange/equivalence/issuer_acceptance_binding.rs.md`; `rust/crates/domains/identity/src/offline/revocation_freshness.rs.md` | Carry exact revoked assertion/issuer authority, accepted claim scope, owner revision and observed freshness; reassess affected current assertions without erasing historical provenance. Test unavailable current issuer after withdrawal: current scope unresolved, historical evidence preserved. | yes |
| 7613 | `rust/crates/domains/identity/src/federation/trust/mod.rs` | retire-duplicate-path | `rust/crates/domains/identity/src/identity_exchange/equivalence/mod.rs.md`; `rust/crates/domains/identity/src/identity_exchange/reconciliation/mod.rs.md` | Do not instantiate separate federation trust subsystem or operational authentication federation in Domain Identity. Economic exchange consumes trust evidence from applicable Security/authoritative policy; preserve distinct agreement, scope, withdrawal and precedence requirements. Acceptance checks every trust role has trace; otherwise root closure blocked, no source deletion. | yes |
| 7614 | `rust/crates/domains/identity/src/federation/trust/trust_agreement.rs` | propose-binding-extension | `rust/crates/domains/identity/src/identity_exchange/external_authority.rs.md`; `rust/crates/domains/identity/src/identity_exchange/equivalence/issuer_acceptance_binding.rs.md` | Extend issuer acceptance evidence to hold immutable trust agreement reference, authority, version, effective interval, applicable purpose and externally validated status. Authoring vs activation distinct; no trust agreement creation by Domain Identity. Test future/non-active revision or missing agreement evidence: unresolved, not accepted. | yes |
| 7615 | `rust/crates/domains/identity/src/federation/trust/trust_revocation.rs` | propose-binding-extension | `rust/crates/domains/identity/src/identity_exchange/equivalence/issuer_acceptance_binding.rs.md`; `rust/crates/domains/identity/src/offline/revocation_freshness.rs.md` | Carry owner-issued withdrawal/revocation reference, effective edition and affected accepted scope; reassess current exchange, retain historical provenance. Test agreement revoked while remote authority unavailable, no fresh favorable claim status or silent substitution. | yes |
| 7616 | `rust/crates/domains/identity/src/federation/trust/trust_scope.rs` | propose-binding-extension | `rust/crates/domains/identity/src/identity_exchange/exchange_context.rs.md`; `rust/crates/domains/identity/src/identity_exchange/equivalence/issuer_acceptance_binding.rs.md` | Bind accepted claim kinds and purpose/scope, issuer/persona namespaces, policy/agreement version and externally reported decision. Test agreement covers attribute X but not Y; Y denied/deferred by owner as appropriate, no disclosure or authentication inferred. | yes |
| 7635 | `rust/crates/domains/identity/src/fraud_evidence/document_manipulation_binding.rs` | PRESERVE_OWNER_REFERENCE | `rust/crates/domains/identity/src/evidence/inconsistencies/compromised_evidence_reference.rs.md`; `rust/crates/domains/identity/src/evidence/documents/authenticity_binding.rs.md` | Retain independently attributed document-integrity/authenticity observation and affected revision. No actual document manipulation detection implemented here; an adverse or absent result is not a fraud verdict, refer authority-owned incident review. | no |
| 7636 | `rust/crates/domains/identity/src/fraud_evidence/duplicate_document.rs` | PRESERVE_OWNER_REFERENCE | `rust/crates/domains/identity/src/evidence/validation/duplicate_evidence.rs.md`; `rust/crates/domains/identity/src/evidence/validation/independence.rs.md` | Retain repeated underlying document identity/revision as evidence-independence observation. Duplicate reference cannot satisfy two required sources and cannot establish fraud; preserve historical observation and distinct subject association. | no |
| 7637 | `rust/crates/domains/identity/src/fraud_evidence/fraud_signal.rs` | PRESERVE_OWNER_REFERENCE | `rust/crates/domains/identity/src/integration/risk/identity_risk_signal.rs.md`; `rust/crates/domains/compliance/src/financial_crime/fraud/fraud_signal_reference.rs.md` | Preserve attributed inconsistency/signal ref and its original scope; Compliance/Risk owns assessment and result. Do not emit automatic person-level fraud classification or score from an anomaly. | no |
| 7638 | `rust/crates/domains/identity/src/fraud_evidence/identity_theft_report.rs` | PRESERVE_OWNER_REFERENCE | `rust/crates/domains/identity/src/disputes/identity_theft_claim.rs.md`; `rust/crates/domains/identity/src/disputes/review_binding.rs.md` | Represent identity-theft report as claimed/disputed and owner-attributed; distinguish report from actual verified incident, correction decision and reviewed outcome. No automatic account changes or public accusation. | no |
| 7639 | `rust/crates/domains/identity/src/fraud_evidence/incident_binding.rs` | PRESERVE_OWNER_REFERENCE | `rust/crates/domains/identity/src/evidence/inconsistencies/escalation_binding.rs.md`; `rust/crates/domains/risk/src/incidents/incident_reference.rs.md` | Preserve incident/escalation reference and independently reported state, with exact evidence revision and unresolved status. Security/Risk own incident handling; no automatic escalation actions or incident resolution from reference presence. | no |
| 7640 | `rust/crates/domains/identity/src/fraud_evidence/mod.rs` | CONSOLIDATE_OBSOLETE_TREE | `rust/crates/domains/identity/src/evidence/inconsistencies/mod.rs.md`; `rust/crates/domains/identity/src/integration/risk/mod.rs.md` | Retire duplicate fraud-evidence facade only; retain inconsistency evidence and authority-owned investigations, dispute and remediation refs. No automatic fraud verdict or independent fraud engine. | no |
| 7641 | `rust/crates/domains/identity/src/fraud_evidence/remediation.rs` | PRESERVE_OWNER_REFERENCE | `rust/crates/domains/identity/src/disputes/resolution.rs.md`; `rust/crates/domains/identity/src/evidence/inconsistencies/escalation_binding.rs.md` | Separate identity-specific correction/dispute resolution from general incident remediation. Keep original report/decision refs and independent owner result; missing owner outcome not resolved. No account or financial mutation. | yes |
| 7642 | `rust/crates/domains/identity/src/fraud_evidence/risk_escalation_binding.rs` | PRESERVE_OWNER_REFERENCE | `rust/crates/domains/identity/src/integration/risk/identity_risk_signal.rs.md`; `rust/crates/domains/identity/src/evidence/inconsistencies/escalation_binding.rs.md` | Retain requested escalation and Risk-owned outcome separately, scoped to the affected evidence and subject context. No implied risk classification, sanction or external notification from an escalation descriptor. | no |
| 7643 | `rust/crates/domains/identity/src/fraud_evidence/suspected_impersonation.rs` | PRESERVE_OWNER_REFERENCE | `rust/crates/domains/identity/src/evidence/inconsistencies/subject_mismatch.rs.md`; `rust/crates/domains/identity/src/disputes/identity_theft_claim.rs.md` | Preserve suspected mismatch as uncertainty-bearing observation, not an impersonation determination. Subject association dispute and provider/security investigation results independent; no automatic account linking or suspension. | no |
| 7644 | `rust/crates/domains/identity/src/fraud_evidence/suspicious_registration.rs` | PRESERVE_OWNER_REFERENCE | `rust/crates/domains/identity/src/evidence/inconsistencies/conflicting_identifiers.rs.md`; `rust/crates/domains/identity/src/evidence/inconsistencies/escalation_binding.rs.md` | Retain conflicting registration identifiers and review/escalation refs with original registration attempt identity. No label of criminality or automatic merge; owner review and qualified result independent. | no |
| 7723 | `rust/crates/domains/identity/src/import/duplicate_resolution.rs` | delegate-preserve | `rust/crates/domains/identity/src/import/duplicate_resolution_binding.rs.md`; `rust/crates/domains/identity/src/resolution/deduplication/duplicate_review.rs.md`; `rust/crates/domains/identity/src/resolution/deduplication/duplicate_resolution.rs.md` | Import produces scoped candidate refs and binds reviewed dedup outcome; dedicated resolution owns decision under supplied authority. Test replay identical source preserves original refs, changed source payload conflicts; ambiguous candidate remains unresolved, never silently merge or become verified. | no |
| 7736 | `rust/crates/domains/identity/src/integration/access_control/abac_binding.rs` | split-owner | `rust/crates/domains/identity/src/integration/access_control/abac_attribute_binding.rs.md`; `rust/crates/domains/identity/src/integration/access_control/permission_reference.rs.md` | Provide economic attribute evidence, scope and revision; Access Control owns policy/ABAC decision, Security protective enforcement. If prior contract requires authorization result, consume opaque owner result bound to exact request/context, not derive from attributes. Test same attribute but changed actor scope retains no authorization inference. | yes |
| 7737 | `rust/crates/domains/identity/src/integration/access_control/authorisation_evidence.rs` | split-owner | `rust/crates/domains/identity/src/integration/access_control/permission_reference.rs.md`; `rust/crates/domains/identity/src/integration/security/protective_decision_reference.rs.md`; `rust/crates/domains/identity/src/integration/security/security_evidence_binding.rs.md` | Permission reference, decision and evidence remain distinct. Supply scoped request, owner authority/effect revision and exact opaque decision evidence only; no authorization from receipt or attribute. Test old-scope decision cannot qualify new Book or disclosure purpose. | yes |
| 7761 | `rust/crates/domains/identity/src/integration/compliance/regulatory_evidence.rs` | split-owner | `rust/crates/domains/identity/src/integration/compliance/result_validity_binding.rs.md`; `rust/crates/domains/identity/src/integration/compliance/screening_result_binding.rs.md`; `rust/crates/domains/identity/src/policies/external_requirements/compliance_binding.rs.md` | Compliance owns regulatory interpretation/decision; bind authoritative evidence reference, subject, jurisdiction/purpose, version, validity, and result. Distinguish no result, stale result, actual owner finding; do not infer statutory compliance or verified identity from a screening observation. | yes |
| 7792 | `rust/crates/domains/identity/src/integration/risk/counterparty_risk_binding.rs` | split-owner | `rust/crates/domains/identity/src/integration/risk/identity_risk_signal.rs.md`; `rust/crates/domains/identity/src/integration/risk/risk_assessment_binding.rs.md`; `rust/crates/domains/identity/src/integration/accounting/counterparty_reference.rs.md` | Bind explicit economic counterparty reference separately from Risk-owned assessment result/scope/revision; no Identity score calculation or accounting effect. Test risk result for counterparty A with changed scope B: mismatch, no risk qualification or identity verification inferred. | yes |
| 7807 | `rust/crates/domains/identity/src/kyb/assessment/assurance_result.rs` | PRESERVE_OWNER_REFERENCE | `rust/crates/domains/identity/src/assurance/assurance_result.rs.md`; `rust/crates/domains/identity/src/business_identity/assessment/business_verification.rs.md` | Preserve business-case scoped assurance result and evidence coverage/limitations separately from registration status, ownership percentages and compliance result; historical outcome retained if case closes. Do not duplicate generic assurance model. | no |
| 7816 | `rust/crates/domains/identity/src/kyb/governance/authorised_representative.rs` | PRESERVE_OWNER_REFERENCE | `rust/crates/domains/identity/src/business_identity/governance/representative_reference.rs.md`; `rust/crates/domains/identity/src/relationships/representation/authority_scope.rs.md` | Preserve separately scoped representative authority reference, issuer, dates, and verification state. Representative identity alone cannot authorize an action; role may expire or be narrower than requested scope. Access Control/Security remain authoritative. | no |
| 7817 | `rust/crates/domains/identity/src/kyb/governance/authority_evidence.rs` | PRESERVE_OWNER_REFERENCE | `rust/crates/domains/identity/src/relationships/representation/authority_document.rs.md`; `rust/crates/domains/identity/src/relationships/representation/representation_evidence.rs.md` | Retain independent source and revision for authority evidence, scope and validity, not just representative identity. Conflicting or expired evidence remains unresolved; no legal authorization inferred. | no |
| 7822 | `rust/crates/domains/identity/src/kyb/lifecycle/closure.rs` | OWNER_LOCAL_APPEND_PROPOSAL | `rust/crates/domains/identity/src/business_identity/lifecycle/mod.rs.md`; `rust/crates/domains/identity/src/lifecycle/closure.rs.md` | Record case closure as an explicit case-scoped historical outcome distinct from entity dissolution or business registration. Preserve unresolved ownership evidence and prior assurance; test closed case for continuing registered entity. Propose append a closure-case discriminator to existing lifecycle contract, not a second KYB tree. Proposed exact owner-local append: rust/crates/domains/identity/src/business_identity/lifecycle/mod.rs.md; predecessor preserved, proposal-only digest 5a95a7cf3e2013fd8c06d6c26c6057e6383986b60d284d22cfcf1b6a6fd59a83. | yes |
| 7837 | `rust/crates/domains/identity/src/kyb/registration/operating_authority.rs` | OWNER_LOCAL_APPEND_PROPOSAL | `rust/crates/domains/identity/src/business_identity/registration/registration_evidence.rs.md`; `rust/crates/domains/identity/src/integration/compliance/due_diligence_requirements.rs.md` | Preserve separate externally issued operating authority reference with scope, issuer, dates and unresolved/expired state. Registration does not prove permission to operate; Compliance supplies applicable requirement and authority result. No authority grant. Proposed exact owner-local append: rust/crates/domains/identity/src/business_identity/registration/registration_evidence.rs.md; predecessor preserved, proposal-only digest c0fe507d5a0acb1eb64cbfbfadd60091c06843ec071c4e316befe284a791f4ba. | yes |
| 7842 | `rust/crates/domains/identity/src/kyc/assessment/decision.rs` | OWNER_LOCAL_APPEND_PROPOSAL | `rust/crates/domains/identity/src/customer_identity/assessment/identity_assessment.rs.md`; `rust/crates/domains/identity/src/verification/evaluation/verification_decision.rs.md` | Keep case decision observation with exact policy/evidence revision, scope, reason and reviewer; distinguish assessment completeness from actual status, payment, access or AML decision. Existing kyc.rs unchanged, do not create kyc/mod.rs. Proposed exact owner-local append: rust/crates/domains/identity/src/customer_identity/assessment/identity_assessment.rs.md; predecessor preserved, proposal-only digest 6b567c5e414a0465f141c1409ff91b2bddd5687e6915826060f632debb61f42b. | yes |
| 7851 | `rust/crates/domains/identity/src/kyc/due_diligence/compliance_binding.rs` | OWNER_REFERENCE_PRESERVATION | `rust/crates/domains/identity/src/customer_identity/due_diligence/requirement_binding.rs.md`; `rust/crates/domains/identity/src/integration/compliance/due_diligence_requirements.rs.md` | Map requirement-binding documentary role to explicit Compliance owner revision/ref and applicability. Keep separate compliance result integration, no duplicated due-diligence engine. If an old outcome reference is involved retain the independently attributed result, never infer from requirement presence. | no |
| 7852 | `rust/crates/domains/identity/src/kyc/due_diligence/enhanced.rs` | PRESERVE_OWNER_REFERENCE | `rust/crates/domains/identity/src/customer_identity/due_diligence/requirement_binding.rs.md`; `rust/crates/domains/identity/src/integration/compliance/due_diligence_requirements.rs.md` | Retain enhanced due diligence as owner-defined profile label and versioned requirement reference; no fixed criteria or universal mandatory branch. Applicable external requirement evidence and independent evaluation separate, not transaction risk decision. | no |
| 7856 | `rust/crates/domains/identity/src/kyc/due_diligence/simplified.rs` | PRESERVE_OWNER_REFERENCE | `rust/crates/domains/identity/src/customer_identity/due_diligence/requirement_binding.rs.md`; `rust/crates/domains/identity/src/integration/compliance/due_diligence_requirements.rs.md` | Retain simplified due diligence profile distinguished from standard/enhanced; applicable scope and authorized exceptions supplied by Compliance. Do not weaken protected requirements or impose bank KYC universally; unknown policy indeterminate. | no |
| 7859 | `rust/crates/domains/identity/src/kyc/due_diligence/standard.rs` | PRESERVE_OWNER_REFERENCE | `rust/crates/domains/identity/src/customer_identity/due_diligence/requirement_binding.rs.md`; `rust/crates/domains/identity/src/integration/compliance/due_diligence_requirements.rs.md` | Retain standard profile reference with applicable requirement edition, not a code hardwired default. Separate required, fulfilled and indeterminate outcomes; preserve old case evidence and external owner applicability. | no |
| 7863 | `rust/crates/domains/identity/src/kyc/identification/identity_verification.rs` | PRESERVE_OWNER_REFERENCE | `rust/crates/domains/identity/src/customer_identity/identification/identity_evidence.rs.md`; `rust/crates/domains/identity/src/verification/verification_result.rs.md` | Bind customer case to exact economic verification result and evidence revisions, not a second verification engine or automatic two-document proof. Distinguish historical legacy claim vs current assurance and independent authorization. | no |
| 7866 | `rust/crates/domains/identity/src/kyc/lifecycle/event_driven_review.rs` | OWNER_LOCAL_APPEND_PROPOSAL | `rust/crates/domains/identity/src/customer_identity/lifecycle/review.rs.md`; `rust/crates/domains/identity/src/lifecycle/reassessment/reassessment_trigger.rs.md` | Retain event-triggered case review descriptor with exact supplied event, original case and policy/evidence revision. Runtime/Automation owns scheduling; trigger not actual assessment completion or change to account. Proposed exact owner-local append: rust/crates/domains/identity/src/customer_identity/lifecycle/review.rs.md; predecessor preserved, proposal-only digest f7fbf089ea14a69544731775c33e41eca4346b95e1f3968d6b2849c0a12a30dc. | yes |
| 7870 | `rust/crates/domains/identity/src/kyc/lifecycle/remediation.rs` | OWNER_LOCAL_APPEND_PROPOSAL | `rust/crates/domains/identity/src/customer_identity/lifecycle/review.rs.md`; `rust/crates/domains/identity/src/lifecycle/reconciliation/reconciliation_result.rs.md` | Preserve remediation as explicit scoped case observation with reason, source evidence, review provenance and independently attributed completion. Unresolved remediation is not closed case or automatic eligibility. Propose append distinct stage/outcome discriminator to existing case review contract. Proposed exact owner-local append: rust/crates/domains/identity/src/customer_identity/lifecycle/review.rs.md; predecessor preserved, proposal-only digest f7fbf089ea14a69544731775c33e41eca4346b95e1f3968d6b2849c0a12a30dc. | yes |
| 7871 | `rust/crates/domains/identity/src/kyc/lifecycle/suspension.rs` | OWNER_LOCAL_APPEND_PROPOSAL | `rust/crates/domains/identity/src/customer_identity/lifecycle/review.rs.md`; `rust/crates/domains/identity/src/lifecycle/transitions/suspension.rs.md` | Preserve explicit case/assurance suspension with reason, scope, validity and independently qualified source, distinct from account suspension or financial restriction. Retain active session as separate external fact. No actual operation or new kyc tree. Proposed exact owner-local append: rust/crates/domains/identity/src/customer_identity/lifecycle/review.rs.md; predecessor preserved, proposal-only digest f7fbf089ea14a69544731775c33e41eca4346b95e1f3968d6b2849c0a12a30dc. | yes |
| 7873 | `rust/crates/domains/identity/src/kyc/onboarding_requirements.rs` | PRESERVE_OWNER_REFERENCE | `rust/crates/domains/identity/src/customer_identity/lifecycle/onboarding.rs.md`; `rust/crates/domains/identity/src/customer_identity/due_diligence/requirement_binding.rs.md` | Onboarding binds case-scoped versioned owner requirements and completion evidence, not blanket bank-grade due diligence or automatic admission. Require explicit applicability, unresolved missing mandatory requirement, and independent owner outcome. | no |
| 7930 | `rust/crates/domains/identity/src/model/assertion.rs` | retire_duplicate_model | `rust/crates/domains/identity/src/identity_attestations/assertions/mod.rs.md`; `rust/crates/domains/identity/src/attributes/attribute.rs.md` | Retire generic legacy assertion type in favour of typed owner models, preserve assertion type, source/validity, version and provenance in compatible schema mapping; do not alias financial attribute assertion to an authentication token. | yes |
| 7933 | `rust/crates/domains/identity/src/model/disclosure.rs` | retire_duplicate_model | `rust/crates/domains/identity/src/privacy/disclosure/disclosure_request.rs.md`; `rust/crates/domains/identity/src/privacy/disclosure/disclosure_result.rs.md` | Retire generic duplicated model; use canonical typed disclosure request and outcome. Preserve recipient/scope, claim references, policy revision and explicit partial/denied delivery distinction via schema mapping. | yes |
| 7935 | `rust/crates/domains/identity/src/model/mod.rs` | retire_duplicate_model | `rust/crates/domains/identity/src/identity_attestations/mod.rs.md`; `rust/crates/domains/identity/src/privacy/mod.rs.md`; `rust/crates/domains/identity/src/profiles/mod.rs.md`; `rust/crates/domains/identity/src/attributes/mod.rs.md` | Do not generate a generic facade over independently owned types. Preserve legacy public wire/consumer identifiers via compatibility registry and typed owner exports, only after actual caller/schema verification; no source deletion now. | yes |
| 7946 | `rust/crates/domains/identity/src/monitoring/mod.rs` | CONSOLIDATE_OBSOLETE_TREE | `rust/crates/domains/identity/src/lifecycle/reassessment/mod.rs.md`; `rust/crates/domains/compliance/src/monitoring/mod.rs.md` | Retire duplicate monitoring facade only; preserve reassessment triggers/evidence changes, authoritative monitoring requirement/result and notifications/closure refs. Runtime/Automation schedules; Compliance observes external monitoring. | no |
| 7947 | `rust/crates/domains/identity/src/monitoring/monitoring_requirements.rs` | PRESERVE_OWNER_REFERENCE | `rust/crates/domains/identity/src/integration/compliance/due_diligence_requirements.rs.md`; `rust/crates/domains/identity/src/lifecycle/reassessment/reassessment_trigger.rs.md` | Keep monitoring requirement source, applicable purpose and edition, separate trigger state and result; actual monitoring scope belongs to Compliance and scheduler to Runtime/Automation. Missing requirement/result remains Unknown; no surveillance enacted. | yes |
| 7948 | `rust/crates/domains/identity/src/monitoring/notification_binding.rs` | PRESERVE_OWNER_REFERENCE | `rust/crates/domains/identity/src/lifecycle/reassessment/reassessment_trigger.rs.md`; `rust/crates/platform/notifications/src/channels/in_app/inbox_delivery.rs.md` | Retain notification requested/report ref separately from event-triggered reassessment and owner-supplied delivery result. No notification sent or implied delivery; purpose scope and original event identity retained. | yes |
| 7952 | `rust/crates/domains/identity/src/monitoring/resolution.rs` | PRESERVE_OWNER_REFERENCE | `rust/crates/domains/identity/src/verification/lifecycle/reassessment.rs.md`; `rust/crates/domains/identity/src/lifecycle/reconciliation/reconciliation_result.rs.md` | Keep reassessment trigger distinct from review result and resolved/unresolved observation; unavailable owner outcome remains unresolved, history retained. No claim of resolution merely by notification or retries. | no |
| 7958 | `rust/crates/domains/identity/src/offline/local_subject_registration.rs` | delegate-preserve | `rust/crates/domains/identity/src/offline/local_registration.rs.md`; `rust/crates/domains/identity/src/profiles/registration/registration_result.rs.md`; `rust/crates/domains/identity/src/integration/offline_sync/reconciliation_binding.rs.md` | Local identity under applicable authorization supports provisional offline request with exact local subject scope and separate profile/claim IDs; synchronization/owner outcome not inferred. Test informal participant with no national ID/connectivity and no current authority lookup: record permitted local provisional scope, missing assurance remains unresolved, no credentials. | no |
| 7983 | `rust/crates/domains/identity/src/policies/jurisdiction/business_identity_requirements.rs` | delegate_preserve | `rust/crates/domains/identity/src/policies/external_requirements/jurisdiction_binding.rs.md`; `rust/crates/domains/identity/src/policies/external_requirements/compliance_binding.rs.md`; `rust/crates/domains/identity/src/business_identity/mod.rs.md` | Compliance owns regulatory applicability; consume versioned business-specific requirements, jurisdiction, purpose and effective time in economic business assessment. Unsupported or absent mandatory profile is Indeterminate, not business registration/operating authority. | yes |
| 7985 | `rust/crates/domains/identity/src/policies/jurisdiction/identifier_scheme_binding.rs` | delegate_preserve | `rust/crates/domains/identity/src/identifiers/identifier_scheme.rs.md`; `rust/crates/domains/identity/src/identifiers/identifier_namespace.rs.md`; `rust/crates/domains/identity/src/policies/external_requirements/jurisdiction_binding.rs.md` | Consume applicable jurisdiction scheme revision and issuer namespace through canonical identifier types; missing scheme is unresolved, never invent national identifier defaults or universal primary keys. | yes |
| 7986 | `rust/crates/domains/identity/src/policies/jurisdiction/jurisdiction_context.rs` | delegate_preserve | `rust/crates/domains/identity/src/foundation/identity_context.rs.md`; `rust/crates/domains/identity/src/policies/external_requirements/jurisdiction_binding.rs.md`; `rust/crates/domains/identity/src/policies/applicability.rs.md` | Carry explicit applicable jurisdiction(s), purpose and time, source and version. Conflicting requirements or missing authority report Indeterminate; no jurisdiction selection based solely on residence, name or location. | yes |
| 7987 | `rust/crates/domains/identity/src/policies/jurisdiction/legal_identity_requirements.rs` | delegate_preserve | `rust/crates/domains/identity/src/policies/external_requirements/compliance_binding.rs.md`; `rust/crates/domains/identity/src/policies/external_requirements/jurisdiction_binding.rs.md`; `rust/crates/domains/identity/src/policies/verification/verification_requirements.rs.md` | Legal requirements come from competent Compliance/Regulatory owner, resolved by exact subject/context revision. Do not infer verified legal personality, legal capacity or national identifier requirement from category alone. | yes |
| 7988 | `rust/crates/domains/identity/src/policies/jurisdiction/mod.rs` | retire_duplicate_facade | `rust/crates/domains/identity/src/policies/external_requirements/mod.rs.md`; `rust/crates/domains/identity/src/policies/applicability.rs.md` | No separate jurisdiction policy engine inside Identity; preserve original four roles through supplied applicability and jurisdiction/Compliance references. Jurisdiction profiles remain configurable, versioned, and never silently substituted. | yes |
| 7990 | `rust/crates/domains/identity/src/policies/organisational/approval_requirements.rs` | delegate_preserve | `rust/crates/domains/identity/src/policies/external_requirements/organisational_requirement_binding.rs.md`; `rust/crates/domains/identity/src/integration/security/obligation_reference.rs.md` | Consume organizational approval requirement and separately confirmed Security/Workflow approval evidence; bind actor, subject, action, scope and version. A requirement or reviewer role alone is not approval. | yes |
| 7991 | `rust/crates/domains/identity/src/policies/organisational/counterparty_policy.rs` | delegate_preserve | `rust/crates/domains/identity/src/policies/external_requirements/organisational_requirement_binding.rs.md`; `rust/crates/domains/identity/src/contracts/transaction_requirements.rs.md` | Preserve subject- and transaction-context assessment against explicit organizational requirement revision, purpose, applicable time and scope; identity assessment cannot approve transaction, ledger or settlement. | yes |
| 7992 | `rust/crates/domains/identity/src/policies/organisational/mod.rs` | retire_duplicate_facade | `rust/crates/domains/identity/src/policies/external_requirements/mod.rs.md`; `rust/crates/domains/identity/src/policies/external_requirements/organisational_requirement_binding.rs.md` | Preserve organizational policy inputs via external requirement interfaces and typed assessment cases. Do not establish second organizational authorization/policy engine; ownership and approval remain external. | yes |
| 7993 | `rust/crates/domains/identity/src/policies/organisational/onboarding_policy.rs` | delegate_preserve | `rust/crates/domains/identity/src/policies/external_requirements/organisational_requirement_binding.rs.md`; `rust/crates/domains/identity/src/profiles/registration/registration_request.rs.md`; `rust/crates/domains/identity/src/profiles/registration/registration_validation.rs.md` | Consume authorized onboarding requirements by Book, purpose and subject category; informal/offline alternative evidence remains lawful under supplied policy. Unknown mandatory requirements block qualification, not registration record existence. | yes |
| 7994 | `rust/crates/domains/identity/src/policies/organisational/reviewer_requirements.rs` | delegate_preserve | `rust/crates/domains/identity/src/policies/verification/review_requirements.rs.md`; `rust/crates/domains/identity/src/verification/review/reviewer_reference.rs.md`; `rust/crates/domains/identity/src/integration/security/verification_authority_reference.rs.md` | Retain explicit reviewer-independence rules and external authorization result, with evidence and review scope bound to revision. Self-review fails when prohibited under supplied policy; do not evaluate permissions independently. | yes |
| 8000 | `rust/crates/domains/identity/src/policies/privacy/collection_policy.rs` | delegate_preserve | `rust/crates/domains/identity/src/privacy/processing_purpose_reference.rs.md`; `rust/crates/domains/identity/src/privacy/lawful_basis_reference.rs.md`; `rust/crates/domains/identity/src/evidence/collection/submission_context.rs.md` | External Privacy/Compliance owns applicability/lawful basis; Identity associates only exact permitted purpose and evidence scope. Unknown authorization cannot be replaced by assumed consent or provision of data. | yes |
| 8001 | `rust/crates/domains/identity/src/policies/privacy/disclosure_policy.rs` | delegate_preserve | `rust/crates/domains/identity/src/privacy/disclosure/disclosure_request.rs.md`; `rust/crates/domains/identity/src/privacy/disclosure/disclosure_projection.rs.md`; `rust/crates/domains/identity/src/integration/security/protective_decision_reference.rs.md` | Preserve versioned purpose/recipient/scope and supplied protective disposition, current at release. Apply projection only to authorized fields; projection completion is not proof of actual delivery. | yes |
| 8002 | `rust/crates/domains/identity/src/policies/privacy/mod.rs` | retire_duplicate_facade | `rust/crates/domains/identity/src/privacy/mod.rs.md`; `rust/crates/domains/identity/src/policies/external_requirements/mod.rs.md` | Retire duplicate privacy policy subsystem; identity consumes versioned retention, disclosure, collection and sensitive-attribute constraints from their authoritative owners, preserving distinct semantic roles and historical input IDs. | yes |
| 8003 | `rust/crates/domains/identity/src/policies/privacy/retention_policy.rs` | delegate_preserve | `rust/crates/domains/identity/src/privacy/retention/retention_policy_binding.rs.md`; `rust/crates/domains/identity/src/privacy/retention/disposal_result_binding.rs.md` | Keep owner-authorized retention revision and expiry, lawful hold and independently reported disposal outcome. Retain opaque historical references when lawful; no blanket perpetual personal-data retention, no auto erasure. | yes |
| 8004 | `rust/crates/domains/identity/src/policies/privacy/sensitive_attribute_policy.rs` | delegate_preserve | `rust/crates/domains/identity/src/privacy/sensitive_attribute_reference.rs.md`; `rust/crates/domains/identity/src/integration/security/protective_decision_reference.rs.md`; `rust/crates/domains/identity/src/privacy/disclosure/field_selection.rs.md` | Sensitive attribute classification and permission remain Security/Compliance owner results. Identity projects minimal fields only; include metadata/log/export disclosure and unknown classification state without exposing values. | yes |
| 8010 | `rust/crates/domains/identity/src/policies/verification/reassessment_policy.rs` | preserve_via_owner_contract | `rust/crates/domains/identity/src/policies/verification/verification_requirements.rs.md`; `rust/crates/domains/identity/src/lifecycle/reassessment/reassessment_trigger.rs.md`; `rust/crates/domains/identity/src/verification/lifecycle/reassessment.rs.md` | Version reassessment rules and evidence freshness independently; supplied owner event schedules reassessment via Runtime, never direct scheduling. Stale evidence cannot qualify current assurance; preserve previous historical result. | yes |
| 8017 | `rust/crates/domains/identity/src/privacy/consent/mod.rs` | retire_duplicate_facade | `rust/crates/domains/identity/src/privacy/consent_reference.rs.md`; `rust/crates/domains/identity/src/privacy/processing_purpose_reference.rs.md`; `rust/crates/domains/identity/src/privacy/lawful_basis_reference.rs.md` | Replace dedicated consent engine with authoritative consent withdrawal/reference and purpose/basis binding. Withdrawn consent blocks new consent-dependent disclosure and triggers reassessment, not automatic erasure or sole lawful-basis assumption. | yes |
| 8023 | `rust/crates/domains/identity/src/privacy/disclosure/disclosure_policy.rs` | delegate_preserve | `rust/crates/domains/identity/src/privacy/disclosure/disclosure_request.rs.md`; `rust/crates/domains/identity/src/integration/security/protective_decision_reference.rs.md`; `rust/crates/domains/identity/src/privacy/disclosure/disclosure_result.rs.md` | Use current external protective policy decision scoped by recipient/purpose, exact disclosed claim references and outcome. Retain denial/partial delivery separately; no new identity disclosure-policy engine. | yes |
| 8027 | `rust/crates/domains/identity/src/privacy/disclosure/redaction.rs` | preserve_via_owner_contract | `rust/crates/domains/identity/src/privacy/disclosure/field_selection.rs.md`; `rust/crates/domains/identity/src/privacy/disclosure/disclosure_projection.rs.md`; `rust/crates/domains/identity/src/integration/security/obligation_reference.rs.md` | Support redacted output by selecting only externally authorized fields and applying required owner-supplied protective obligations. Unknown/missing scope prevents release; indirect metadata and logs cannot disclose masked values. | yes |
| 8028 | `rust/crates/domains/identity/src/privacy/disclosure/selective_disclosure.rs` | preserve_via_owner_contract | `rust/crates/domains/identity/src/privacy/disclosure/selective_claim_projection.rs.md`; `rust/crates/domains/identity/src/identity_attestations/verifiable_claims/selective_disclosure_binding.rs.md`; `rust/crates/domains/identity/src/privacy/disclosure/disclosure_result.rs.md` | Separate semantic claim selection, supplied provider proof/result, authority decision and observed delivery. Do not build crypto or claim proof implementation; unknown result remains incomplete even after projection. | yes |
| 8034 | `rust/crates/domains/identity/src/privacy/retention/anonymisation_binding.rs` | delegate_preserve | `rust/crates/domains/identity/src/privacy/retention/disposal_request.rs.md`; `rust/crates/domains/identity/src/privacy/retention/disposal_result_binding.rs.md`; `rust/crates/domains/identity/src/privacy/retention/historical_reference_preservation.rs.md` | External authority determines anonymisation/disposal applicability and supplies independent result. Preserve distinct proposed/authorized/observed stage and historical validity, distinguish pseudonymisation from verified anonymisation; no raw residue claim without evidence. | yes |
| 8045 | `rust/crates/domains/identity/src/privacy/rights/mod.rs` | retire_duplicate_facade | `rust/crates/domains/identity/src/privacy/corrections/mod.rs.md`; `rust/crates/domains/identity/src/privacy/retention/mod.rs.md`; `rust/crates/domains/identity/src/integration/books/portability_binding.rs.md` | Do not claim rights disabled; retain access, correction, restriction, export/portability, erasure, hold, anonymisation and distinct external receipt outcomes using corrections/retention/portability owners. Applicable rights are determined by authoritative legal/privacy policy. | yes |
| 8072 | `rust/crates/domains/identity/src/profiles/registration/subject_registration.rs` | preserve_via_owner_contract | `rust/crates/domains/identity/src/subjects/subject_registry.rs.md`; `rust/crates/domains/identity/src/profiles/registration/registration_request.rs.md`; `rust/crates/domains/identity/src/profiles/registration/registration_result.rs.md` | Separate subject and profile creation, preserve scoped registration evidence/candidate duplicates and original operation identity. Reviewed linking belongs to resolution. No automatic merge/verification on match, and no mandatory national ID if permitted alternatives suffice. | yes |
| 8081 | `rust/crates/domains/identity/src/profiles/views/public_profile.rs` | preserve_via_owner_contract | `rust/crates/domains/identity/src/profiles/views/authorised_projection.rs.md`; `rust/crates/domains/identity/src/privacy/disclosure/field_selection.rs.md`; `rust/crates/domains/identity/src/privacy/disclosure/disclosure_result.rs.md` | Treat public view as purpose-scoped authorized projection, not public-by-default visibility; explicitly mark public/restricted semantics in policy edition. Unauthorized public projection cannot release personal data or cross-Book references. | yes |
| 8082 | `rust/crates/domains/identity/src/profiles/views/restricted_profile.rs` | preserve_via_owner_contract | `rust/crates/domains/identity/src/profiles/views/authorised_projection.rs.md`; `rust/crates/domains/identity/src/privacy/sensitive_attribute_reference.rs.md`; `rust/crates/domains/identity/src/privacy/disclosure/field_selection.rs.md` | Restricted view is a separately authorized field projection with evidence for current recipient/purpose scope, immutable historical identifier and no implicit cross-Book access. Current disclosure evidence required even for historical query. | yes |
| 8095 | `rust/crates/domains/identity/src/recovery/incomplete_disclosure.rs` | propose-binding-extension | `rust/crates/domains/identity/src/privacy/disclosure/disclosure_receipt.rs.md`; `rust/crates/domains/identity/src/privacy/disclosure/disclosure_result.rs.md`; `rust/crates/domains/identity/src/lifecycle/reconciliation/uncertain_external_result.rs.md` | Propagate original disclosure operation identity, purpose/recipient and observed partial delivery evidence; current protective decision needed for any surviving scope. Owner reports complete/partial/unknown independently. Test interrupted partial delivery then permission withdrawal: no reissue automatically, no recall inference, no new disclosure. | yes |
| 8096 | `rust/crates/domains/identity/src/recovery/interrupted_credential_operation.rs` | split-owner | `rust/crates/platform/identity/src/recovery/lifecycle/reconciliation.rs.md`; `rust/crates/domains/identity/src/identity_attestations/lifecycle/revocation.rs.md`; `rust/crates/domains/identity/src/lifecycle/reconciliation/uncertain_external_result.rs.md` | Platform Identity owns interrupted authentication credential reconciliation; Domain Identity owns interrupted economic attestation. Preserve exact original operation and uncertain outcome until owner evidence; never auto-reissue. Test lost reply to attestation revoke and uncertain authentication result: neither creates new operation or implies outcome of other owner. | yes |
| 8101 | `rust/crates/domains/identity/src/recovery/mod.rs` | retire-duplicate-path | `rust/crates/domains/identity/src/lifecycle/reconciliation/mod.rs.md`; `rust/crates/platform/identity/src/recovery/lifecycle/mod.rs.md` | No parallel generalized recovery subsystem in Domain Identity; retain operation-specific lifecycle reconciliation and delegate actual Platform Identity credential/transport/storage recovery. Closure requires tests/evidence for every interrupted case including partial disclosure and original operation, not source deletion. | yes |
| 8102 | `rust/crates/domains/identity/src/recovery/reconciliation.rs` | delegate-preserve | `rust/crates/domains/identity/src/lifecycle/reconciliation/reconciliation_result.rs.md`; `rust/crates/domains/identity/src/lifecycle/reconciliation/uncertain_external_result.rs.md` | Keep same original operation/effect scope, source versions and owner outcome; incomplete or conflicting result remains unresolved. Test lost post-commit response vs interruption before commit, recover exact owner evidence, no speculative repeat/new operation ID. | no |
| 8103 | `rust/crates/domains/identity/src/recovery/recovery_plan.rs` | propose-binding-extension | `rust/crates/domains/identity/src/lifecycle/reconciliation/mod.rs.md`; `rust/crates/domains/identity/src/contracts/operation_context.rs.md`; `rust/crates/domains/identity/src/lifecycle/reconciliation/reconciliation_result.rs.md` | Document owner-specific plan reference, immutable original operation, expected evidence, safe unresolved state, and planned next classification only; Runtime/Database orchestrate recovery and Security authorizes actual action. Test predecessor changed or conflicting plan: stale/unknown, no replay or operational instructions. | yes |
| 8104 | `rust/crates/domains/identity/src/recovery/recovery_verification.rs` | propose-binding-extension | `rust/crates/domains/identity/src/lifecycle/reconciliation/reconciliation_result.rs.md`; `rust/crates/domains/identity/src/verification/evaluation/verification_receipt.rs.md` | Verification of recovery is a separate scoped owner evidence check of original operation and committed result, not ordinary successful verification. Test partial external result plus valid local receipt but unmatched operation/revision: remain unresolved; no unsupported assurance or inferred delivery. | yes |
| 8114 | `rust/crates/domains/identity/src/relationships/personal/authorised_representative.rs` | preserve_via_owner_contract | `rust/crates/domains/identity/src/relationships/representation/representative.rs.md`; `rust/crates/domains/identity/src/relationships/representation/representation_evidence.rs.md`; `rust/crates/domains/identity/src/relationships/representation/representation_scope.rs.md` | Represent legal or declared representative separately from operational actor. Preserve scope, issuer, dates, verification and unresolved/terminated status; a representative's broader title cannot override narrower power or grant Vimbai access. | yes |
| 8122 | `rust/crates/domains/identity/src/relationships/representation/authorisation_binding.rs` | delegate_preserve | `rust/crates/domains/identity/src/relationships/representation/representation_verification.rs.md`; `rust/crates/domains/identity/src/integration/security/protective_decision_reference.rs.md`; `rust/crates/domains/identity/src/integration/access_control/permission_reference.rs.md` | Bind legal representation evidence to independently supplied operational authorization result only for matching actor/subject/action/scope/revision; representation facts cannot create grants. | yes |
| 8134 | `rust/crates/domains/identity/src/resolution/consolidation/merge_approval.rs` | preserve_via_owner_contract | `rust/crates/domains/identity/src/resolution/consolidation/consolidation_plan.rs.md`; `rust/crates/domains/identity/src/resolution/consolidation/consolidation_result.rs.md`; `rust/crates/domains/identity/src/integration/security/protective_decision_reference.rs.md` | Reviewed consolidation proposal pins current original identities, evidence, mapping and affected scopes. Approval is tied to exact plan revision; stale or unknown approval yields no merge. Financial historic references remain resolvable and account privileges never transfer implicitly. | yes |
| 8139 | `rust/crates/domains/identity/src/resolution/consolidation/split_identity.rs` | preserve_via_owner_contract | `rust/crates/domains/identity/src/resolution/consolidation/correction.rs.md`; `rust/crates/domains/identity/src/resolution/consolidation/reference_preservation.rs.md`; `rust/crates/domains/identity/src/resolution/consolidation/consolidation_result.rs.md` | Preserve authorized corrective split via append-only mapping correction, original IDs, effective time, affected links and review evidence. Prior committed finance references remain intact; no deletion or privilege transfer. Historical ambiguity visible. | yes |
| 8150 | `rust/crates/domains/identity/src/screening/adverse_information_binding.rs` | OWNER_LOCAL_APPEND_PROPOSAL | `rust/crates/domains/identity/src/integration/compliance/screening_result_binding.rs.md`; `rust/crates/domains/identity/src/integration/compliance/result_validity_binding.rs.md` | Preserve attributed external adverse-information result reference, source/purpose and validity; incomplete or contested result remains unresolved. Compliance owns interpretation; no adverse inference or profiling in Identity. Proposed exact owner-local append: rust/crates/domains/identity/src/integration/compliance/screening_result_binding.rs.md; predecessor preserved, proposal-only digest abc58664ccf98042268a3b53e842a3fda314649e203a60d3afaf02a455076f9c. | yes |
| 8151 | `rust/crates/domains/identity/src/screening/applicable_requirements.rs` | OWNER_LOCAL_APPEND_PROPOSAL | `rust/crates/domains/identity/src/integration/compliance/due_diligence_requirements.rs.md`; `rust/crates/domains/identity/src/counterparties/assurance_requirements.rs.md`; `rust/crates/domains/identity/src/counterparties/transaction_binding/identity_evidence_binding.rs.md` | Retain purpose/transaction-scoped requirement reference, policy/evidence revision and validity; report only identity assessment evidence. Missing owner policy remains indeterminate, not AML compliance or authorization. Proposed exact owner-local append: rust/crates/domains/identity/src/counterparties/transaction_binding/identity_evidence_binding.rs.md; predecessor preserved, proposal-only digest af29c5b85c32a5f38c842a0f74d53365c7d3a183cf96003f264968a5f2fc3b43. | yes |
| 8152 | `rust/crates/domains/identity/src/screening/compliance_result.rs` | MAP_EXACT_DOCUMENTARY_ROLE | `rust/crates/domains/identity/src/integration/compliance/screening_result_binding.rs.md` | Existing result binding explicitly holds Compliance result ref, assessed scope, policy edition and owner-reported status; narrow old result role to this documented interface. Compliance result is not Identity permission, risk score or posting approval. | no |
| 8154 | `rust/crates/domains/identity/src/screening/false_positive_review.rs` | OWNER_LOCAL_APPEND_PROPOSAL | `rust/crates/domains/identity/src/integration/compliance/screening_result_binding.rs.md`; `rust/crates/domains/compliance/src/financial_crime/sanctions/false_positive_resolution.rs.md` | Retain owner-supplied reviewed resolution and original potential-match/result ref with scope and validity. An unresolved or stale review is not a cleared result; no Identity adjudication or real screening. Proposed exact owner-local append: rust/crates/domains/identity/src/integration/compliance/screening_result_binding.rs.md; predecessor preserved, proposal-only digest abc58664ccf98042268a3b53e842a3fda314649e203a60d3afaf02a455076f9c. | yes |
| 8155 | `rust/crates/domains/identity/src/screening/identity_eligibility.rs` | OWNER_LOCAL_APPEND_PROPOSAL | `rust/crates/domains/identity/src/counterparties/assurance_requirements.rs.md`; `rust/crates/domains/identity/src/counterparties/transaction_binding/counterparty_assurance.rs.md`; `rust/crates/domains/identity/src/counterparties/transaction_binding/identity_evidence_binding.rs.md` | Preserve separately identified satisfied/unsatisfied/indeterminate identity requirement outcome (only scope-bound reference); do not equate with AML status, transaction approval, ledger admission or account permission. Unknown policy/evidence blocks qualification. Proposed exact owner-local append: rust/crates/domains/identity/src/counterparties/transaction_binding/identity_evidence_binding.rs.md; predecessor preserved, proposal-only digest af29c5b85c32a5f38c842a0f74d53365c7d3a183cf96003f264968a5f2fc3b43. | yes |
| 8157 | `rust/crates/domains/identity/src/screening/mod.rs` | CONSOLIDATE_OBSOLETE_TREE | `rust/crates/domains/identity/src/integration/compliance/mod.rs.md`; `rust/crates/domains/compliance/src/financial_crime/sanctions/mod.rs.md` | Retire old parallel screening facade only; external Compliance owns screening/monitoring determination; Identity binds exact scoped requirement, request, result and validity, with no actual surveillance or sanctions adjudication. | no |
| 8159 | `rust/crates/domains/identity/src/screening/politically_exposed_person_binding.rs` | OWNER_LOCAL_APPEND_PROPOSAL | `rust/crates/domains/identity/src/integration/compliance/screening_result_binding.rs.md`; `rust/crates/domains/compliance/src/due_diligence/politically_exposed_person_reference.rs.md` | Retain external PEP-related result ref only, with exact scope, provenance and edition; no Identity list matching, inferred classification or automated denial. Applicable Compliance decision remains separate. Proposed exact owner-local append: rust/crates/domains/identity/src/integration/compliance/screening_result_binding.rs.md; predecessor preserved, proposal-only digest abc58664ccf98042268a3b53e842a3fda314649e203a60d3afaf02a455076f9c. | yes |
| 8160 | `rust/crates/domains/identity/src/screening/potential_match.rs` | OWNER_LOCAL_APPEND_PROPOSAL | `rust/crates/domains/identity/src/integration/compliance/screening_result_binding.rs.md`; `rust/crates/domains/compliance/src/financial_crime/sanctions/potential_match.rs.md` | Retain owner-attributed potential-match status separately from confirmed identity or review result; unresolved candidate is not adverse verdict, no automatic merge or eligibility action. Proposed exact owner-local append: rust/crates/domains/identity/src/integration/compliance/screening_result_binding.rs.md; predecessor preserved, proposal-only digest abc58664ccf98042268a3b53e842a3fda314649e203a60d3afaf02a455076f9c. | yes |
| 8161 | `rust/crates/domains/identity/src/screening/reassessment.rs` | PRESERVE_OWNER_REFERENCE | `rust/crates/domains/identity/src/lifecycle/reassessment/reassessment_trigger.rs.md`; `rust/crates/domains/identity/src/integration/compliance/screening_result_binding.rs.md` | Reassessment input retains original case/result ref, trigger, changed evidence and owner policy edition. A scheduled or requested review never establishes new screening outcome; external owner supplies result. | no |
| 8162 | `rust/crates/domains/identity/src/screening/sanctions_binding.rs` | OWNER_LOCAL_APPEND_PROPOSAL | `rust/crates/domains/identity/src/integration/compliance/screening_result_binding.rs.md`; `rust/crates/domains/compliance/src/financial_crime/sanctions/sanctions_decision_reference.rs.md` | Retain applicable Compliance sanctions result/decision ref and scope/validity distinct from identity attributes. No sanctions determination in Domain Identity, no inference of clearance from absence, no transaction authorization. Proposed exact owner-local append: rust/crates/domains/identity/src/integration/compliance/screening_result_binding.rs.md; predecessor preserved, proposal-only digest abc58664ccf98042268a3b53e842a3fda314649e203a60d3afaf02a455076f9c. | yes |
| 8163 | `rust/crates/domains/identity/src/screening/screening_freshness.rs` | MAP_EXACT_DOCUMENTARY_ROLE | `rust/crates/domains/identity/src/integration/compliance/result_validity_binding.rs.md` | Use scoped result-validity binding for owner-reported validity period/current observation, retain previous result historically. Expired, unavailable and unknown remain distinct, not a cleared screening status. | no |
| 8164 | `rust/crates/domains/identity/src/screening/screening_request.rs` | MAP_EXACT_DOCUMENTARY_ROLE | `rust/crates/domains/identity/src/integration/compliance/screening_request_reference.rs.md` | Existing documentary request ref preserves request identity, case scope, owner and reported state, specifically excludes actual screening. Map only that role, not operation execution; keep request distinct from outcome. | no |
| 8166 | `rust/crates/domains/identity/src/screening/transaction_context.rs` | OWNER_LOCAL_APPEND_PROPOSAL | `rust/crates/domains/identity/src/counterparties/transaction_binding/participant_reference.rs.md`; `rust/crates/domains/identity/src/counterparties/transaction_binding/identity_evidence_binding.rs.md` | Preserve opaque transaction-context ref, participant role, purpose, policy/evidence revision and validity in the scoped requirement evidence association; no transaction content or posting authority. Same participant with two contexts must remain distinct. Proposed exact owner-local append: rust/crates/domains/identity/src/counterparties/transaction_binding/identity_evidence_binding.rs.md; predecessor preserved, proposal-only digest af29c5b85c32a5f38c842a0f74d53365c7d3a183cf96003f264968a5f2fc3b43. | yes |
| 8167 | `rust/crates/domains/identity/src/screening/transaction_monitoring_binding.rs` | PRESERVE_OWNER_REFERENCE | `rust/crates/domains/identity/src/integration/compliance/screening_result_binding.rs.md`; `rust/crates/domains/compliance/src/financial_crime/aml/transaction_monitoring_requirement.rs.md` | Retain authoritative monitoring requirement/outcome reference for exact transaction scope; Identity neither runs monitoring nor infers AML compliance, clearance or admission from a descriptor. Owner applicability and actual result independent. | yes |
| 8169 | `rust/crates/domains/identity/src/security/book_scope.rs` | delegate_authoritative_owner | `rust/crates/domains/identity/src/integration/books/book_reference.rs.md`; `rust/crates/domains/identity/src/foundation/identity_scope.rs.md`; `rust/crates/domains/identity/src/integration/tenancy/scope_binding.rs.md` | Books/Tenancy establish actual permitted resource boundary; Identity consumes scope and checks exact subject/reference binding. Missing or mismatched Book scope cannot authorize read/write; no independent resource-grant subsystem. | no |
| 8170 | `rust/crates/domains/identity/src/security/disclosure_enforcement.rs` | delegate_authoritative_owner | `rust/crates/domains/identity/src/integration/security/protective_decision_reference.rs.md`; `rust/crates/domains/identity/src/privacy/disclosure/disclosure_result.rs.md` | Security/Access Control enforce actual release, Identity binds current protection and projection result; unavailable decision remains uncertain, possibly earlier delivery is retained as observed receipt; no separate enforcement. | no |
| 8171 | `rust/crates/domains/identity/src/security/encryption_binding.rs` | delegate_authoritative_owner | `rust/crates/domains/identity/src/integration/security/security_context_reference.rs.md`; `rust/crates/domains/identity/src/integration/security/security_evidence_binding.rs.md` | Approved security infrastructure owns key/encryption operations; preserve opaque encryption requirement and independent qualified result scope. No raw key/credential, no plaintext fallback, no claim that authorization is inferred from ciphertext. | no |
| 8172 | `rust/crates/domains/identity/src/security/export_authorisation.rs` | delegate_authoritative_owner | `rust/crates/domains/identity/src/integration/security/protective_decision_reference.rs.md`; `rust/crates/domains/identity/src/privacy/disclosure/disclosure_request.rs.md`; `rust/crates/domains/identity/src/integration/books/portability_binding.rs.md` | External Security/Access Control decide export protection and scope; Book portability coordinates authorized artefact, Identity supplies exact request/field refs. Unknown or narrower recipient scope means no disclosure. | no |
| 8173 | `rust/crates/domains/identity/src/security/field_level_access.rs` | delegate_authoritative_owner | `rust/crates/domains/identity/src/integration/access_control/abac_attribute_binding.rs.md`; `rust/crates/domains/identity/src/integration/security/obligation_reference.rs.md`; `rust/crates/domains/identity/src/privacy/disclosure/field_selection.rs.md` | Access Control/Security own field protective decisions. Identity transforms only authorized selected fields; deny, unknown and partial evidence distinct. Search metadata and logs obey same scope. | no |
| 8174 | `rust/crates/domains/identity/src/security/mod.rs` | retire_duplicate_facade | `rust/crates/domains/identity/src/integration/security/mod.rs.md`; `rust/crates/domains/identity/src/integration/access_control/mod.rs.md`; `rust/crates/domains/identity/src/integration/tenancy/mod.rs.md` | Do not recreate security engine or broad facade. Retain actor, scope, approval, protected disclosure, encryption/handling and evidence obligations as authoritative integration bindings with existing owner verdicts. | no |
| 8175 | `rust/crates/domains/identity/src/security/organisation_scope.rs` | delegate_authoritative_owner | `rust/crates/domains/identity/src/integration/tenancy/organisation_reference.rs.md`; `rust/crates/domains/identity/src/integration/tenancy/scope_binding.rs.md` | Tenancy defines organization membership and scope. Identity reference and actor relation retain original tenant/book and authorized scope; same subject elsewhere does not transfer access. | no |
| 8176 | `rust/crates/domains/identity/src/security/permission_binding.rs` | delegate_authoritative_owner | `rust/crates/domains/identity/src/integration/access_control/permission_reference.rs.md`; `rust/crates/domains/identity/src/integration/security/protective_decision_reference.rs.md` | Permission reference and independent protective outcome are both needed where applicable, bound to exact action and subject. Presence of positive access grant alone is not Security permit or ledger receipt. | no |
| 8177 | `rust/crates/domains/identity/src/security/reviewer_authorisation.rs` | delegate_authoritative_owner | `rust/crates/domains/identity/src/integration/security/verification_authority_reference.rs.md`; `rust/crates/domains/identity/src/verification/review/reviewer_reference.rs.md` | Security/Access Control authorize reviewer; Identity retains reviewer evidence, independent policy constraints, relevant revision and time. A self-review that supplied policy prohibits remains unqualified. | no |
| 8180 | `rust/crates/domains/identity/src/security/segregation_of_duties.rs` | delegate_authoritative_owner | `rust/crates/domains/identity/src/integration/security/obligation_reference.rs.md`; `rust/crates/domains/identity/src/policies/verification/review_requirements.rs.md` | Actual segregation policy and approvals are supplied by protective/workflow authority. Identity records independence requirement and externally qualified fulfillment, no local substitute permission engine; separate proposal and review identity. | no |
| 8181 | `rust/crates/domains/identity/src/security/sensitive_data_binding.rs` | delegate_authoritative_owner | `rust/crates/domains/identity/src/privacy/sensitive_attribute_reference.rs.md`; `rust/crates/domains/identity/src/integration/security/security_evidence_binding.rs.md` | Security owns classification and handling obligations; bind opaque classification/obligation evidence, exact attribute scope and current permission; not another classification engine or broad raw attribute exposure. | no |
| 8182 | `rust/crates/domains/identity/src/security/subject_actor_distinction.rs` | preserve_via_owner_contract | `rust/crates/domains/identity/src/integration/platform_identity/authenticated_actor_reference.rs.md`; `rust/crates/domains/identity/src/integration/platform_identity/subject_account_binding.rs.md`; `rust/crates/domains/identity/src/subjects/subject_reference.rs.md` | Retain economic subject separately from authenticated actor, account binding separately from authorization; one actor may act for subject only through independent owner decision, e.g. representative evidence alone grants no access. | no |
| 8184 | `rust/crates/domains/identity/src/sovereignty/cross_border_disclosure.rs` | delegate_preserve | `rust/crates/domains/identity/src/privacy/disclosure/disclosure_request.rs.md`; `rust/crates/domains/identity/src/privacy/disclosure/disclosure_result.rs.md`; `rust/crates/domains/identity/src/identity_exchange/exchange_context.rs.md`; `rust/crates/domains/identity/src/policies/external_requirements/jurisdiction_binding.rs.md` | Keep source/destination jurisdiction, recipient/purpose, policy version, actual authorized transfer/disclosure and delivery evidence. Authority joins legality/protection decisions outside Identity; no cross-border exchange merely because peer reference exists; unresolved residency restrictions block. | yes |
| 8185 | `rust/crates/domains/identity/src/sovereignty/data_residency_binding.rs` | delegate_preserve | `rust/crates/domains/identity/src/policies/external_requirements/jurisdiction_binding.rs.md`; `rust/crates/domains/identity/src/integration/books/component_descriptor.rs.md`; `rust/crates/domains/identity/src/integration/security/obligation_reference.rs.md` | Data/storage and authoritative Privacy/Compliance owners decide placement/residency; Identity consumes jurisdiction/placement-obligation evidence and scoped descriptor. Unknown actual placement or requirement cannot qualify residency; no new infrastructure manager. | yes |
| 8186 | `rust/crates/domains/identity/src/sovereignty/identity_authority.rs` | preserve_via_owner_contract | `rust/crates/domains/identity/src/authorities/authority.rs.md`; `rust/crates/domains/identity/src/authorities/authority_namespace.rs.md`; `rust/crates/domains/identity/src/identity_exchange/external_authority.rs.md` | Preserve independent authority namespaces, claim capability and scope, versioned transfer evidence and unresolved conflict/partition. No automatic global authority replacement or migration of account permissions. | yes |
| 8187 | `rust/crates/domains/identity/src/sovereignty/independent_verification.rs` | preserve_via_owner_contract | `rust/crates/domains/identity/src/identity_attestations/verifiable_claims/proof_result_binding.rs.md`; `rust/crates/domains/identity/src/authorities/verification/verification_result.rs.md`; `rust/crates/domains/identity/src/offline/cached_authority_evidence.rs.md` | Preserve ability to independently verify supported attestations using approved providers, pinned issuer/claim proof and freshness. Cached evidence must not claim live verification or current revocation if disconnected; unsupported proof is unresolved. | yes |
| 8188 | `rust/crates/domains/identity/src/sovereignty/jurisdiction_binding.rs` | delegate_preserve | `rust/crates/domains/identity/src/policies/external_requirements/jurisdiction_binding.rs.md`; `rust/crates/domains/identity/src/identity_exchange/exchange_context.rs.md` | Retain exact jurisdiction evidence and versioned profile applicability, conflicting sovereign policies explicitly unresolved. Consume authority result, do not independently select governing law or infer residency from a label. | yes |
| 8189 | `rust/crates/domains/identity/src/sovereignty/local_identity_control.rs` | preserve_via_owner_contract | `rust/crates/domains/identity/src/offline/local_registration.rs.md`; `rust/crates/domains/identity/src/offline/local_profile_management.rs.md`; `rust/crates/domains/identity/src/integration/books/book_reference.rs.md` | Support locally controlled records and authorized offline registration/update without mandatory central service. Original namespace, revision and evidence provenance retained; remote verification absence/freshness explicit, no fabricated global authority. | yes |
| 8190 | `rust/crates/domains/identity/src/sovereignty/mod.rs` | retire_duplicate_facade | `rust/crates/domains/identity/src/offline/mod.rs.md`; `rust/crates/domains/identity/src/identity_exchange/mod.rs.md`; `rust/crates/domains/identity/src/integration/books/portability_binding.rs.md`; `rust/crates/domains/identity/src/authorities/mod.rs.md` | Keep sovereignty as cross-owner architectural guarantee with separate evidence for local control, residency, independent verification, lawful exchange and portability. Do not generate a competing infrastructure facade; no central registration dependency or mandatory AI/provider. | yes |
| 8191 | `rust/crates/domains/identity/src/sovereignty/portability_binding.rs` | delegate_authoritative_owner | `rust/crates/domains/identity/src/integration/books/portability_binding.rs.md`; `rust/crates/domains/identity/src/contracts/portability_contract.rs.md`; `rust/crates/domains/identity/src/privacy/retention/historical_reference_preservation.rs.md` | Books owns authorised export/import container and portability. Identity preserves opaque record IDs, version and scope, lawful references; separate consent/permission and verified portable artifact, no automatic authorization transfer. | no |
| 8192 | `rust/crates/domains/identity/src/sovereignty/sovereignty_evidence.rs` | preserve_via_owner_contract | `rust/crates/domains/identity/src/integration/audit/assessment_evidence_reference.rs.md`; `rust/crates/domains/identity/src/integration/books/portability_binding.rs.md`; `rust/crates/domains/identity/src/offline/cached_authority_evidence.rs.md` | Aggregate independent observations of local control, purpose-limited exchange, verified portability, issuer independence and offline limitations by source/edition; no single label or self-attestation establishes sovereignty. Preserve evidence without raw private records. | yes |
| 8261 | `rust/crates/domains/identity/src/verification/lifecycle/evidence_collection.rs` | PRESERVE_OWNER_REFERENCE | `rust/crates/domains/identity/src/verification/lifecycle/submission.rs.md`; `rust/crates/domains/identity/src/evidence/collection/evidence_request.rs.md`; `rust/crates/domains/identity/src/evidence/collection/submission.rs.md` | Preserve requested evidence and submitted reference observation, case scope, authorized purpose and provenance. Do not collect real evidence here or conflate submission with accepted/evaluated verification. Unknown owner state remains explicit. | no |
| 8263 | `rust/crates/domains/identity/src/verification/lifecycle/initiation.rs` | OWNER_LOCAL_APPEND_PROPOSAL | `rust/crates/domains/identity/src/verification/verification_request.rs.md`; `rust/crates/domains/identity/src/verification/verification_case.rs.md` | Preserve separately requested verification and recorded case initiation observation; no activation merely from request. Bind requirement revision, purpose and case reference; unknown case/owner result not initiated. No actual runtime operation. Proposed exact owner-local append: rust/crates/domains/identity/src/verification/verification_case.rs.md; predecessor preserved, proposal-only digest f73ed5c9e1acfc21a0184eb373cae1c04607d6aafe85cfc8b1208037a75ef926. | yes |
| 8274 | `rust/crates/domains/identity/src/verification/requirements/policy_resolution.rs` | PRESERVE_OWNER_REFERENCE | `rust/crates/domains/identity/src/policies/policy_resolution.rs.md`; `rust/crates/domains/identity/src/verification/requirements/resolved_requirement.rs.md` | Preserve policy resolution observation and exact applicable requirement-set revision as distinct typed inputs; missing owner resolution or conflicting edition yields Indeterminate, not automatic acceptance. No rule algorithm or legal applicability determination here. | no |

# Does not own

No duplicate identity, screening, verification, credential, biometric, Security, Access Control, Database, Runtime, Offline Sync, Data, Events or documents authority. Platform Identity owns authentication and credential lifecycle; economic identity records scoped evidence and references. Applicable protective, regulatory, legal and operational authorities retain all actual decisions. This proposal authorizes no real processing, collection, disclosure, access grant, source movement, removal or operational policy adoption.

# Invariants

All 174 older named planned roles have one explicit decision row. An existing canonical reference digest proves only reference integrity, not scope equivalence, runtime implementation, disclosure authority or actual decision. Proposed retired names mean no competing planned implementation path, never deletion of an existing source or historical design. Preserve original IDs, provenance, scope, historical owner outcomes and compatibility; keep separately meaningful controls independently qualified. Where the revised owner is narrower, add only the explicit proposed contract extension needed for the old capability, retaining existing bytes and owner authority.

# Integration

```text
original Identity capability inventory and existing scoped owner evidence
    ↓
proposed canonical ownership / preserve-split-extend-retire mapping
    ↓
revised owner-local contract, independent reviewer and future acceptance evidence
```

# Scalability

No semantic limit is imposed on legitimate source capability identities and owner evidence references. Process bounded review groups with stable continuation and explicit incomplete dispositions; no silent omission.

# Determinism

Pin source and revised owner versions, exact path identities and predecessor content digests. Same evidence and proposed owner rule yield the same mapping. Later change invalidates qualification of affected rows rather than rewriting history.

# Resource safety

Future Safe Rust, isolated synthetic fixtures, booked scope and bounded work; no raw protected identity or credential records, real biometric processing, external requests, live security operations or actual financial posting here. Cancellation preserves original references and incomplete state.

# Errors

Unmapped role, incompatible owner scope, missing reference, incomplete authority, conflicting evidence or changed source revision is not success. Keep affected identity and required owner evidence explicit; no duplicate fallback owner, inferred consent or silent retirement.

# Serialization

Maintain versioned old path, revised owner-reference path, source and predecessor digest, decision kind, required scope and ownership, approval-state and proposed acceptance. Distinguish proposal, approved design, implemented behavior, independent verification and unknown runtime result.

# Testing

**Proposed; NotRun.** ID146-MAP-174: use the exact 174 original path identities and remove only one mapped role from a synthetic review manifest. The result is incomplete, not a successful reconciliation. Restore that exact row; verify referenced canonical predecessor digests, the explicitly preserved scope and individually stated acceptance test. A completed documentary mapping does not qualify operation, legal authority, security effect or runtime acceptance. Owner review of material scope changes remains required.

---

## PART XXI — Capabilities retained from the earlier identity design

> This was `IDENTITY-DESIGN.md`. Parts I–XX above revise it and govern wherever the two overlap, including file paths. Every capability below that Parts I–XX do not cover remains required. Section numbers below are the earlier design's own.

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


---

## How the two halves fit together

Compared on 2026-12-26. Parts I to XXIV above are the newer design. Part XXI below them, "Capabilities retained from the earlier identity
design", is the older one. This section settles where they differ. Read it first: where it speaks, it governs both.

The table under "Proposed Revision 211 compatibility bridge" and the "completion map" compare the two halves by meaning. They were marked as
proposals. **Their preserved behaviour is now required**, with the file locations given here. That approval covers the design only: no code
changes follow from it by itself.

### Where files go

The newer layout stands. The older design names 444 source files that the newer layout does not have. 398 of them are placed one by one in the
tables at the end. 38 are `mod.rs` files of folders that are not created. The other eight are seven files kept where they were and the `mod.rs` of
`privacy/rights/`.

**Nine files are added to the newer layout**, because nothing in it did their job. Seven are the kept ones and the last two have a new place:

| Added under `src/` | Why |
| --- | --- |
| `attributes/names/transliteration_binding.rs` | Keeps a name and its spelling in another script together, without treating them as proof of identity |
| `identifiers/internal/pseudonymous_reference.rs` | A stand-in id for one purpose, which cannot be linked across purposes |
| `evidence/provenance/transformation_history.rs` | What was done to a document after it was collected |
| `assurance/dimensions/evidence_freshness.rs` | How old the evidence is, as its own measure |
| `subjects/natural_person/capacity_evidence.rs` | Evidence that a person may act for themselves |
| `privacy/rights/erasure_request.rs`, `portability_request.rs` | Two rights that `privacy/corrections/` does not cover |
| `business_identity/registration/operating_authority.rs` | Being registered is not being licensed |
| `lifecycle/reconciliation/incomplete_disclosure.rs` | Sharing that was interrupted |

A specification of an earlier file that is not to be built says so in its first line and stays, because its requirements still apply.

**Other files:**

| Subject | Rule |
| --- | --- |
| `docs/components/…-CONTRACT.md`, `docs/subsystems/…` | Not created. The specification beside each file, and the folder's `mod.rs.md`, do this |
| `docs/architecture/` | The lower-case names that exist are used, such as `subject-model.md` for `SUBJECT_MODEL.md` |
| `examples/` | Seven examples. `fixtures/` holds made-up data, not Rust files |
| Tests | Both lists apply. Cargo runs only files directly inside `tests/`, so add `tests/suite.rs`, which names every test file in the folders. Earlier test folders follow the tables at the end: `kyc` is `customer_identity`, `federation` is `identity_exchange`, `credentials` is `attestations`, `screening` is `compliance_integration` |
| `contracts/*.schema.json` | The names in section 48. The earlier `kyc-case`, `kyb-case`, `identity-credential` and `federated-assertion` are `customer-identity-case`, `business-identity-case`, `identity-attestation` and `exchanged-assertion`. `identity-document` belongs to Documents |
| `IDENTITY-DESIGN.md` | Does not exist any more. It is the earlier half of this file |

### Decisions

| Question | Decision |
| --- | --- |
| Domain identity or platform identity | This crate knows who a customer, supplier or company is. `platform/identity` knows who is signing in. Neither proves the other |
| Credentials | Passwords, passkeys and sign-in tokens belong to `platform/identity`. Here an "attestation" is a statement by some authority about a person or business |
| Screening, sanctions and transaction monitoring | Compliance does them. This crate sends who to check and keeps a reference to the answer |
| Fraud | This crate reports that evidence does not match. Risk and Security decide what it means |
| Biometrics | Only a reference to a result and its permission. Never the fingerprint, face or voice data. Another way to prove identity is always offered |
| Where data is stored | Policy from Compliance, applied by the platform. No global Vimbai identity database exists |
| Risk score | None here. The fixed 0, 20 and 80 of `kyc.rs` are kept only as history |
| Number of documents | Never enough by itself. Two copies from one source count once |
| Income | Exact decimal with its currency, or unknown. Never zero for unknown |
| Verified | Always "this claim, on this evidence, under this policy, on this date". There is no single "verified person" flag |
| Two records for one person | Suggested by the system, decided by a reviewer, and reversible. Ledger references never change |
| Death or closure | A date and evidence. The record stays readable, and new activity is checked separately |
| Consent withdrawn | Stops new uses that depended on it. It does not erase what the law requires to be kept |
| Dependencies | `vimbai_common` and `vimbai_store`, as today. No other domain is imported; the application layer passes references and results in |

### State rules

The four files in `contracts/state_machines/` must allow these steps and no others. Every step records who, when, why and the version it changed. A
step taken from an old version is refused.

| Record | From | To |
| --- | --- | --- |
| Profile | (new) | Registered |
| | Registered | Active, Retired |
| | Active | Suspended, Retired |
| | Suspended | Active, Retired |
| | Retired | Archived |
| Evidence | (new) | Submitted |
| | Submitted | Accepted, Rejected |
| | Accepted | Expired, Revoked, Replaced |
| Verification | (new) | Unverified |
| | Unverified | Evidence submitted |
| | Evidence submitted | Under assessment |
| | Under assessment | Verified, Partly verified, Rejected, Undetermined |
| | Verified, Partly verified | Reassessment required, Suspended, Expired, Disputed, Revoked |
| | Rejected, Undetermined | Reassessment required |
| | Reassessment required, Suspended, Expired, Disputed | Under assessment, Revoked |
| Attestation | (new) | Requested |
| | Requested | Issued, Refused |
| | Issued | Suspended, Expired, Revoked, Replaced |
| | Suspended | Issued, Expired, Revoked |

- Archived, Rejected evidence, Refused, Replaced and Revoked have no way out. A person who is verified again gets a new case that points to the old
  one.
- While reassessment is required, the claim no longer counts as verified. Today's code leaves the old "verified" in place, which is one of the
  faults this design corrects.
- These are the states of whole records. The state of one attribute (unknown, declared, observed, corroborated, verified, disputed, expired,
  revoked) is worked out from its source, dates and checks. It is not stored as one more status.

### Build order

Section 65, with one change: phases 1 to 3 are done as far as this document can do them. Start at phase 4, tests that pin what `kyc.rs` does
today.

### Still open

- The contents of the JSON schemas in section 48. The names, owners and state steps are settled. The fields are to be taken from the file
  specifications when each type is built.
- Most file specifications describe references and boundaries more than behaviour. Check each one before building from it, and add the fields and
  rules it lacks.
- Which verification policies apply in each country. That needs a qualified person, not a design.
- `platform/identity` checks authenticator codes properly since 2026-12-26, but its sign-in route does not yet count wrong codes. It is a separate
  crate. Close that before relying on a second factor as strong evidence.

No test named in this design has been run.

### The 398 earlier files, one by one

Paths are under `src/`, without `.rs`.

**`assurance/`**

| Earlier file | Build it in |
| --- | --- |
| `assurance_policy` | `policies/assurance/assurance_requirements` |
| `lifecycle/assurance_downgrade`, `lifecycle/assurance_upgrade` | `assurance/lifecycle/reassessment` |
| `lifecycle/assurance_expiry` | `assurance/lifecycle/validity` |
| `lifecycle/assurance_issuance` | `assurance/lifecycle/issuance` |
| `lifecycle/assurance_revocation` | `assurance/lifecycle/withdrawal` |

**`attributes/`**

| Earlier file | Build it in |
| --- | --- |
| `contact/contact_verification` | `verification/checks/contact_verification` |
| `economic/financial_fact_binding` | `attributes/economic/income_evidence` |
| `organisational/business_classification` | `business_identity/business_classification` |
| `organisational/legal_form` | `attributes/organisational/legal_form_reference` |
| `organisational/registration_status` | `business_identity/registration/registration_status` |

**`authorities/`**

| Earlier file | Build it in |
| --- | --- |
| `sources/community_attestation` | `authorities/sources/community_authority` |
| `verification/authority_revocation`, `verification/authority_validation` | `authorities/verification/authority_validity` |
| `verification/authority_status` | `authorities/authority_status` |
| `verification/evidence_reliability` | `assurance/dimensions/issuer_reliability` |
| `verification/jurisdiction_applicability` | `authorities/authority_capabilities` |

**`biometric_evidence/`**

| Earlier file | Build it in |
| --- | --- |
| `alternative_verification` | `evidence/biometric/alternative_verification` |
| `biometric_evidence_reference` | `evidence/biometric/evidence_reference` |
| `collection_authorisation`, `processing_purpose` | `privacy/processing_purpose_reference` |
| `deletion_binding`, `retention_binding` | `evidence/biometric/retention_binding` |
| `liveness_result_binding` | `evidence/biometric/liveness_result_binding` |
| `subject_association_binding` | `evidence/biometric/subject_association` |
| `verification_result_binding` | `evidence/biometric/verification_result_binding` |

**`concurrency/`**

| Earlier file | Build it in |
| --- | --- |
| `attribute_revision_guard`, `expected_state`, `operation_version`, `profile_revision_guard` | `lifecycle/revisions/revision_guard` |
| `conflict_classification`, `reconciliation_binding` | `lifecycle/reconciliation/reconciliation_result` |
| `credential_revocation_guard` | `identity_attestations/lifecycle/revocation` |
| `evidence_submission_guard` | `evidence/collection/submission` |
| `identity_merge_guard` | `resolution/consolidation/consolidation_plan` |
| `registration_guard` | `profiles/registration/registration_validation` |
| `verification_transition_guard` | `lifecycle/transition_validation` |

**`contracts/`**

| Earlier file | Build it in |
| --- | --- |
| `disclosure_provider` | `privacy/disclosure/disclosure_request` |
| `operation_outcome` | `contracts/assessment_result` |
| `policy_provider` | `contracts/policy_requirements` |

**`counterparties/`**

| Earlier file | Build it in |
| --- | --- |
| `beneficiary_identity` | `counterparties/roles/beneficiary` |
| `borrower_identity` | `counterparties/roles/borrower` |
| `customer_identity` | `counterparties/roles/customer` |
| `donor_identity` | `counterparties/roles/donor` |
| `employee_identity` | `counterparties/roles/employee` |
| `institutional_identity` | `counterparties/roles/institutional_participant` |
| `investor_identity` | `counterparties/roles/investor` |
| `lender_identity` | `counterparties/roles/lender` |
| `supplier_identity` | `counterparties/roles/supplier` |

**`credentials/`**

| Earlier file | Build it in |
| --- | --- |
| `assertions/assertion_validity`, `lifecycle/expiry` | `identity_attestations/lifecycle/validity` |
| `assertions/assurance_assertion` | `identity_attestations/assertions/assurance_assertion` |
| `assertions/attribute_assertion` | `identity_attestations/assertions/attribute_assertion` |
| `assertions/identity_assertion` | `identity_attestations/assertions/identity_assertion` |
| `assertions/verification_assertion` | `identity_attestations/assertions/verification_assertion` |
| `credential_registry` | `identity_attestations/attestation_registry` |
| `credential_schema` | `identity_attestations/attestation_schema` |
| `credential_type` | `identity_attestations/attestation_type` |
| `identity_credential` | `identity_attestations/attestation` |
| `issuer_reference` | `identity_attestations/issuer_reference` |
| `lifecycle/issuance` | `identity_attestations/lifecycle/issuance_request` |
| `lifecycle/presentation`, `verifiable/presentation_binding` | `identity_attestations/verifiable_claims/presentation_reference` |
| `lifecycle/renewal` | `identity_attestations/lifecycle/replacement` |
| `lifecycle/revocation` | `identity_attestations/lifecycle/revocation` |
| `lifecycle/suspension` | `identity_attestations/lifecycle/suspension` |
| `subject_binding` | `identity_attestations/subject_binding` |
| `verifiable/credential_binding`, `verifiable/credential_status_binding` | `identity_attestations/verifiable_claims/credential_reference` |
| `verifiable/proof_verification_binding` | `identity_attestations/verifiable_claims/proof_result_binding` |
| `verifiable/selective_disclosure_binding` | `identity_attestations/verifiable_claims/selective_disclosure_binding` |

**`distributed/`**

| Earlier file | Build it in |
| --- | --- |
| `assertion_consistency`, `conflicting_identity_claims` | `identity_exchange/reconciliation/conflicting_assertions` |
| `authority_transfer`, `identity_authority_scope` | `authorities/authority` |
| `concurrent_registration` | `resolution/deduplication/duplicate_candidate` |
| `data_locality_binding` | `policies/external_requirements/jurisdiction_binding` |
| `distributed_profile_version` | `identity_exchange/reconciliation/revision_resolution` |
| `distributed_subject_reference` | `identity_exchange/external_subject_reference` |
| `namespace_resolution` | `identity_exchange/reconciliation/namespace_resolution` |
| `partition_context` | `identity_exchange/exchange_context` |
| `reconciliation_binding` | `integration/offline_sync/reconciliation_binding` |
| `revocation_propagation_binding` | `offline/revocation_freshness` |

**`documents/`**

| Earlier file | Build it in |
| --- | --- |
| `document_reference` | `evidence/documents/document_reference` |
| `document_registry` | `evidence/evidence_registry` |
| `document_requirements` | `evidence/documents/document_requirements` |
| `document_type`, `organisational/constitutional_document`, `organisational/incorporation_certificate`, `organisational/institutional_document`, `organisational/operating_licence`, `organisational/registration_certificate`, `organisational/tax_certificate`, `personal/alternative_document`, `personal/birth_certificate`, `personal/driving_licence`, `personal/national_identity`, `personal/passport`, `personal/residence_permit`, `supporting/address_evidence`, `supporting/employment_evidence`, `supporting/income_evidence` | `evidence/evidence_type` |
| `identity_document` | `evidence/documents/identity_evidence_binding` |
| `processing/document_consistency` | `evidence/inconsistencies/conflicting_attributes` |
| `processing/extracted_attribute_mapping` | `integration/multimodal/extracted_attribute_binding` |
| `processing/extraction_binding`, `processing/multimodal_binding`, `processing/ocr_binding` | `evidence/documents/extraction_result_binding` |
| `processing/human_review` | `verification/review/manual_review` |
| `supporting/ownership_evidence_binding` | `business_identity/ownership/ownership_evidence` |
| `supporting/representation_evidence` | `relationships/representation/representation_evidence` |

**`events/`**

| Earlier file | Build it in |
| --- | --- |
| `credential_revoked` | `events/attestation_revoked` |
| `identity_merged` | `events/identity_consolidated` |

**`evidence/`**

| Earlier file | Build it in |
| --- | --- |
| `collection/collection_policy` | `policies/evidence_acceptance/acceptable_evidence` |
| `evidence_provenance` | `foundation/provenance` |
| `lifecycle/expiry` | `evidence/lifecycle/expiration` |

**`federation/`**

| Earlier file | Build it in |
| --- | --- |
| `exchange/assurance_exchange` | `identity_exchange/exchange/assurance_exchange` |
| `exchange/attribute_exchange` | `identity_exchange/exchange/attribute_exchange` |
| `exchange/disclosure_binding` | `privacy/disclosure/disclosure_result` |
| `exchange/evidence_reference_exchange` | `identity_exchange/exchange/evidence_reference_exchange` |
| `exchange/identity_request` | `identity_exchange/exchange/identity_request` |
| `exchange/identity_response` | `identity_exchange/exchange/identity_response` |
| `external_authority` | `identity_exchange/external_authority` |
| `federated_profile` | `identity_exchange/external_profile_reference` |
| `federated_subject` | `identity_exchange/external_subject_reference` |
| `federation_context` | `identity_exchange/exchange_context` |
| `identity_namespace` | `identity_exchange/identity_namespace` |
| `reconciliation/authority_precedence`, `reconciliation/conflicting_assertions` | `identity_exchange/reconciliation/conflicting_assertions` |
| `reconciliation/external_subject_resolution` | `identity_exchange/reconciliation/namespace_resolution` |
| `reconciliation/reconciliation_result` | `identity_exchange/reconciliation/exchange_outcome` |
| `reconciliation/revocation_binding` | `identity_exchange/reconciliation/revision_resolution` |
| `trust/assurance_equivalence` | `identity_exchange/equivalence/assurance_equivalence` |
| `trust/issuer_acceptance` | `identity_exchange/equivalence/issuer_acceptance_binding` |
| `trust/trust_agreement`, `trust/trust_revocation`, `trust/trust_scope` | `authorities/authority_trust_binding` |

**`foundation/`**

| Earlier file | Build it in |
| --- | --- |
| `identifiers` | `identifiers/identifier` |
| `identity_authority` | `authorities/authority` |

**`fraud_evidence/`**

| Earlier file | Build it in |
| --- | --- |
| `compromised_evidence`, `document_manipulation_binding` | `evidence/inconsistencies/compromised_evidence_reference` |
| `conflicting_identifiers` | `evidence/inconsistencies/conflicting_identifiers` |
| `duplicate_document` | `evidence/validation/duplicate_evidence` |
| `fraud_signal`, `risk_escalation_binding`, `suspicious_registration` | `integration/risk/identity_risk_signal` |
| `identity_theft_report` | `disputes/identity_theft_claim` |
| `incident_binding` | `evidence/inconsistencies/escalation_binding` |
| `remediation` | `disputes/resolution` |
| `suspected_impersonation` | `evidence/inconsistencies/subject_mismatch` |

**`identifiers/`**

| Earlier file | Build it in |
| --- | --- |
| `internal/external_reference` | `identifiers/internal/external_reference_mapping` |
| `personal/alternative_identifier` | `identifiers/identifier_scheme` |

**`import/`**

| Earlier file | Build it in |
| --- | --- |
| `duplicate_resolution` | `import/duplicate_resolution_binding` |

**`integration/`**

| Earlier file | Build it in |
| --- | --- |
| `access_control/abac_binding` | `integration/access_control/abac_attribute_binding` |
| `access_control/authorisation_evidence` | `integration/access_control/permission_reference` |
| `access_control/rbac_binding` | `integration/access_control/rbac_result_binding` |
| `accounting/economic_participant` | `integration/accounting/economic_participant_reference` |
| `accounting/financial_fact_reference` | `attributes/economic/financial_relationship_reference` |
| `audit/disclosure_evidence` | `privacy/disclosure/disclosure_result` |
| `audit/identity_change_evidence` | `integration/audit/historical_record_binding` |
| `audit/verification_evidence` | `integration/audit/assessment_evidence_reference` |
| `compliance/regulatory_evidence` | `integration/compliance/result_validity_binding` |
| `compliance/screening_results` | `integration/compliance/screening_result_binding` |
| `multimodal/document_extraction`, `multimodal/verification_evidence` | `integration/multimodal/extraction_result_reference` |
| `multimodal/extracted_attributes` | `integration/multimodal/extracted_attribute_binding` |
| `platform_identity/authenticated_actor` | `integration/platform_identity/authenticated_actor_reference` |
| `platform_identity/authentication_evidence` | `integration/platform_identity/account_reference` |
| `risk/counterparty_risk_binding`, `risk/risk_assessment_reference` | `integration/risk/risk_assessment_binding` |

**`kyb/`**

| Earlier file | Build it in |
| --- | --- |
| `assessment/assurance_result` | `verification/verification_result` |
| `assessment/business_verification` | `business_identity/assessment/business_verification` |
| `assessment/compliance_binding` | `business_identity/assessment/compliance_binding` |
| `assessment/ownership_verification_binding` | `business_identity/assessment/ownership_evidence_assessment` |
| `assessment/representative_verification` | `business_identity/assessment/representative_verification` |
| `business_case`, `lifecycle/closure` | `business_identity/business_case` |
| `business_classification` | `business_identity/business_classification` |
| `business_identity` | `business_identity/business_identity` |
| `governance/authorised_representative` | `business_identity/governance/representative_reference` |
| `governance/authority_evidence` | `relationships/representation/representation_evidence` |
| `governance/director_reference` | `business_identity/governance/director_reference` |
| `governance/officer_reference` | `business_identity/governance/officer_reference` |
| `governance/trustee_reference` | `business_identity/governance/trustee_reference` |
| `lifecycle/onboarding` | `business_identity/lifecycle/onboarding` |
| `lifecycle/ownership_change` | `business_identity/lifecycle/ownership_change_binding` |
| `lifecycle/periodic_review` | `business_identity/lifecycle/reassessment` |
| `lifecycle/registration_change` | `business_identity/lifecycle/registration_change` |
| `ownership/beneficial_owner_binding` | `business_identity/ownership/beneficial_owner_binding` |
| `ownership/controlling_person_binding` | `business_identity/ownership/controlling_person_binding` |
| `ownership/ownership_binding` | `business_identity/ownership/ownership_binding` |
| `ownership/ownership_evidence` | `business_identity/ownership/ownership_evidence` |
| `ownership/unresolved_ownership` | `business_identity/ownership/unresolved_ownership` |
| `registration/incorporation_evidence` | `business_identity/registration/incorporation_evidence` |
| `registration/operating_authority` | `business_identity/registration/operating_authority` |
| `registration/registration_evidence` | `business_identity/registration/registration_evidence` |
| `registration/registration_status` | `business_identity/registration/registration_status` |
| `registration/registry_binding` | `business_identity/registration/registry_binding` |

**`kyc/`**

| Earlier file | Build it in |
| --- | --- |
| `assessment/assurance_binding` | `customer_identity/assessment/assurance_binding` |
| `assessment/decision` | `customer_identity/assessment/identity_assessment` |
| `assessment/requirement_evaluation` | `customer_identity/assessment/requirement_evaluation` |
| `assessment/risk_binding` | `customer_identity/assessment/risk_result_binding` |
| `assessment/screening_binding` | `customer_identity/assessment/screening_result_binding` |
| `case` | `customer_identity/case` |
| `case_registry` | `customer_identity/case_registry` |
| `customer_classification` | `customer_identity/customer_classification` |
| `customer_context` | `customer_identity/customer_context` |
| `due_diligence/compliance_binding`, `due_diligence/simplified`, `due_diligence/standard`, `onboarding_requirements` | `customer_identity/due_diligence/requirement_binding` |
| `due_diligence/enhanced` | `customer_identity/due_diligence/additional_evidence` |
| `due_diligence/expected_activity` | `customer_identity/due_diligence/expected_activity_assertion` |
| `due_diligence/purpose_of_relationship` | `customer_identity/due_diligence/purpose_of_relationship` |
| `due_diligence/source_of_funds_evidence` | `customer_identity/due_diligence/source_of_funds_evidence` |
| `due_diligence/source_of_wealth_evidence` | `customer_identity/due_diligence/source_of_wealth_evidence` |
| `identification/customer_identity` | `customer_identity/identification/customer_identity` |
| `identification/identity_attributes` | `customer_identity/identification/identity_attributes` |
| `identification/identity_evidence` | `customer_identity/identification/identity_evidence` |
| `identification/identity_verification` | `verification/verification_request` |
| `lifecycle/closure` | `customer_identity/lifecycle/closure` |
| `lifecycle/event_driven_review`, `lifecycle/remediation`, `lifecycle/suspension` | `customer_identity/lifecycle/review` |
| `lifecycle/onboarding` | `customer_identity/lifecycle/onboarding` |
| `lifecycle/periodic_review` | `customer_identity/lifecycle/periodic_reassessment` |

**`lifecycle/`**

| Earlier file | Build it in |
| --- | --- |
| `activation` | `lifecycle/transitions/activation` |
| `archival` | `lifecycle/transitions/archival` |
| `closure` | `lifecycle/transitions/retirement` |
| `entity_dissolution_evidence` | `lifecycle/transitions/entity_dissolution_evidence` |
| `expiry` | `lifecycle/reassessment/evidence_expiry` |
| `profile_revision` | `lifecycle/revisions/revision` |
| `reactivation` | `lifecycle/transitions/reactivation` |
| `reassessment` | `lifecycle/reassessment/reassessment_trigger` |
| `registration` | `lifecycle/transitions/registration` |
| `revocation` | `verification/lifecycle/revocation` |
| `subject_death_evidence` | `lifecycle/transitions/subject_death_evidence` |
| `suspension` | `lifecycle/transitions/suspension` |
| `verification` | `verification/verification_status` |

**`model/`**

| Earlier file | Build it in |
| --- | --- |
| `assertion` | `identity_attestations/attestation` |
| `assurance` | `assurance/assurance_result` |
| `attribute` | `attributes/attribute` |
| `disclosure` | `privacy/disclosure/disclosure_result` |
| `evidence` | `evidence/evidence` |
| `profile` | `profiles/profile` |
| `relationship` | `relationships/relationship` |
| `status` | `lifecycle/lifecycle_state` |
| `subject` | `subjects/subject` |
| `verification` | `verification/verification_case` |

**`monitoring/`**

| Earlier file | Build it in |
| --- | --- |
| `assurance_expiry` | `lifecycle/reassessment/assurance_expiry` |
| `attribute_change` | `lifecycle/reassessment/attribute_change` |
| `authority_status_change` | `lifecycle/reassessment/authority_status_change` |
| `conflicting_evidence` | `lifecycle/reassessment/conflicting_evidence` |
| `evidence_expiry` | `lifecycle/reassessment/evidence_expiry` |
| `monitoring_requirements` | `policies/assurance/assurance_validity` |
| `notification_binding` | `events/publication_binding` |
| `ownership_change_binding` | `business_identity/lifecycle/ownership_change_binding` |
| `reassessment_trigger` | `lifecycle/reassessment/reassessment_trigger` |
| `registration_status_change` | `lifecycle/reassessment/registration_status_change` |
| `resolution` | `lifecycle/reconciliation/reconciliation_result` |

**`offline/`**

| Earlier file | Build it in |
| --- | --- |
| `local_subject_registration` | `offline/local_registration` |

**`policies/`**

| Earlier file | Build it in |
| --- | --- |
| `jurisdiction/business_identity_requirements`, `jurisdiction/jurisdiction_context`, `jurisdiction/legal_identity_requirements` | `policies/external_requirements/jurisdiction_binding` |
| `jurisdiction/compliance_binding`, `privacy/collection_policy`, `privacy/disclosure_policy` | `policies/external_requirements/compliance_binding` |
| `jurisdiction/identifier_scheme_binding` | `identifiers/identifier_scheme` |
| `organisational/approval_requirements`, `organisational/counterparty_policy`, `organisational/onboarding_policy` | `policies/external_requirements/organisational_requirement_binding` |
| `organisational/reviewer_requirements` | `policies/verification/review_requirements` |
| `policy_applicability` | `policies/applicability` |
| `policy_validation` | `policies/validation` |
| `privacy/retention_policy` | `privacy/retention/retention_policy_binding` |
| `privacy/sensitive_attribute_policy` | `privacy/sensitive_attribute_reference` |
| `verification/assurance_requirements` | `policies/assurance/assurance_requirements` |
| `verification/evidence_acceptance` | `policies/evidence_acceptance/acceptable_evidence` |
| `verification/reassessment_policy` | `policies/assurance/assurance_validity` |

**`privacy/`**

| Earlier file | Build it in |
| --- | --- |
| `consent/consent_binding`, `consent/consent_evidence`, `consent/consent_scope`, `consent/consent_withdrawal` | `privacy/consent_reference` |
| `consent/processing_reassessment` | `lifecycle/reassessment/reassessment_trigger` |
| `data_minimisation` | `privacy/identity_data_minimisation` |
| `disclosure/disclosure_policy` | `policies/external_requirements/compliance_binding` |
| `disclosure/disclosure_receipt` | `privacy/disclosure/disclosure_result` |
| `disclosure/disclosure_scope` | `privacy/disclosure/disclosure_request` |
| `disclosure/redaction` | `privacy/disclosure/field_selection` |
| `disclosure/selective_disclosure` | `privacy/disclosure/selective_claim_projection` |
| `lawful_basis_binding` | `privacy/lawful_basis_reference` |
| `privacy_context` | `foundation/identity_context` |
| `processing_purpose` | `privacy/processing_purpose_reference` |
| `retention/anonymisation_binding`, `retention/disposal_binding` | `privacy/retention/disposal_result_binding` |
| `retention/legal_hold_binding`, `retention/retention_period` | `privacy/retention/retention_policy_binding` |
| `rights/access_request` | `privacy/corrections/access_request_reference` |
| `rights/correction_request` | `privacy/corrections/correction_request` |
| `rights/restriction_request` | `privacy/corrections/restriction_request_reference` |
| `sensitive_attributes` | `privacy/sensitive_attribute_reference` |

**`profiles/`**

| Earlier file | Build it in |
| --- | --- |
| `management/profile_archival` | `profiles/management/profile_retirement` |
| `management/profile_linking` | `resolution/linking/profile_link` |
| `registration/duplicate_detection` | `resolution/matching/candidate_generation` |
| `registration/registration_evidence` | `profiles/registration/registration_validation` |
| `registration/subject_registration` | `profiles/registration/registration_request` |
| `views/public_profile`, `views/restricted_profile` | `profiles/views/authorised_projection` |

**`recovery/`**

| Earlier file | Build it in |
| --- | --- |
| `incomplete_disclosure` | `lifecycle/reconciliation/incomplete_disclosure` |
| `interrupted_credential_operation`, `uncertain_external_verification` | `lifecycle/reconciliation/uncertain_external_result` |
| `interrupted_evidence_submission` | `lifecycle/reconciliation/incomplete_evidence_submission` |
| `interrupted_identity_merge` | `lifecycle/reconciliation/incomplete_identity_consolidation` |
| `interrupted_registration` | `lifecycle/reconciliation/incomplete_registration` |
| `interrupted_verification` | `lifecycle/reconciliation/incomplete_verification` |
| `reconciliation`, `recovery_plan`, `recovery_verification` | `lifecycle/reconciliation/reconciliation_result` |

**`relationships/`**

| Earlier file | Build it in |
| --- | --- |
| `organisational/membership_binding` | `relationships/organisational/membership_reference` |
| `personal/authorised_representative`, `representation/representative_identity` | `relationships/representation/representative` |
| `representation/authorisation_binding`, `representation/authority_document`, `representation/representation_claim` | `relationships/representation/representation_evidence` |
| `representation/authority_scope` | `relationships/representation/representation_scope` |
| `representation/authority_validity` | `relationships/representation/representation_validity` |

**`resolution/`**

| Earlier file | Build it in |
| --- | --- |
| `consolidation/merge_approval` | `resolution/consolidation/consolidation_request` |
| `consolidation/merge_history` | `resolution/consolidation/reference_preservation` |
| `consolidation/merge_proposal`, `consolidation/merge_validation` | `resolution/consolidation/consolidation_plan` |
| `consolidation/split_identity` | `resolution/consolidation/correction` |
| `deduplication/duplicate_resolution` | `resolution/deduplication/resolution_outcome` |
| `matching/ambiguity` | `resolution/matching/confidence` |

**`screening/`**

| Earlier file | Build it in |
| --- | --- |
| `adverse_information_binding`, `politically_exposed_person_binding`, `potential_match`, `sanctions_binding`, `transaction_monitoring_binding` | `integration/compliance/screening_result_binding` |
| `applicable_requirements`, `identity_eligibility`, `transaction_context` | `contracts/transaction_requirements` |
| `compliance_result`, `screening_freshness` | `integration/compliance/result_validity_binding` |
| `counterparty_assurance` | `counterparties/transaction_binding/counterparty_assurance` |
| `false_positive_review` | `resolution/deduplication/false_match` |
| `identity_evidence_binding` | `counterparties/transaction_binding/identity_evidence_binding` |
| `participant_reference` | `counterparties/transaction_binding/participant_reference` |
| `reassessment` | `lifecycle/reassessment/reassessment_trigger` |
| `screening_request` | `integration/compliance/screening_request_reference` |
| `subject_mapping` | `integration/compliance/subject_mapping` |

**`security/`**

| Earlier file | Build it in |
| --- | --- |
| `authenticated_actor_binding`, `subject_actor_distinction` | `integration/platform_identity/authenticated_actor_reference` |
| `book_scope`, `organisation_scope` | `foundation/identity_scope` |
| `disclosure_enforcement`, `export_authorisation` | `integration/security/protective_decision_reference` |
| `encryption_binding` | `integration/security/obligation_reference` |
| `field_level_access` | `privacy/disclosure/field_selection` |
| `permission_binding` | `integration/access_control/permission_reference` |
| `reviewer_authorisation`, `segregation_of_duties` | `verification/review/reviewer_reference` |
| `security_context_binding` | `integration/security/security_context_reference` |
| `security_evidence` | `integration/security/security_evidence_binding` |
| `sensitive_data_binding` | `privacy/sensitive_attribute_reference` |
| `verification_authority_binding` | `integration/security/verification_authority_reference` |

**`sovereignty/`**

| Earlier file | Build it in |
| --- | --- |
| `cross_border_disclosure`, `data_residency_binding`, `jurisdiction_binding` | `policies/external_requirements/jurisdiction_binding` |
| `identity_authority` | `authorities/authority` |
| `independent_verification` | `offline/offline_verification` |
| `local_identity_control` | `offline/local_profile_management` |
| `portability_binding` | `integration/books/portability_binding` |
| `sovereignty_evidence` | `foundation/provenance` |

**`subjects/`**

| Earlier file | Build it in |
| --- | --- |
| `collective/association` | `subjects/collective/association_reference` |
| `collective/community` | `subjects/collective/community_reference` |
| `collective/cooperative` | `subjects/collective/cooperative_reference` |
| `collective/household` | `subjects/collective/household_reference` |
| `collective/informal_group` | `subjects/collective/collective_identity` |
| `institutional/custom_entity` | `subjects/subject_type` |
| `institutional/foundation`, `institutional/trust` | `subjects/institutional/institutional_identity` |
| `institutional/government` | `subjects/institutional/government_reference` |
| `institutional/international_organisation` | `subjects/institutional/international_entity_reference` |
| `institutional/public_institution` | `subjects/institutional/public_authority_reference` |
| `legal_entity/dissolution` | `lifecycle/transitions/entity_dissolution_evidence` |
| `legal_entity/legal_name` | `attributes/names/legal_name` |
| `natural_person/nationality` | `attributes/civil/nationality` |
| `natural_person/residency` | `attributes/civil/residency` |

**`verification/`**

| Earlier file | Build it in |
| --- | --- |
| `checks/conflicting_evidence` | `evidence/inconsistencies/conflicting_attributes` |
| `evaluation/verification_receipt` | `verification/verification_result` |
| `lifecycle/evidence_collection` | `evidence/collection/evidence_request` |
| `lifecycle/expiry` | `assurance/lifecycle/validity` |
| `lifecycle/initiation` | `verification/verification_request` |
| `requirements/applicability` | `policies/applicability` |
| `requirements/policy_resolution` | `policies/policy_resolution` |
| `requirements/requirement` | `verification/requirements/requirement_set` |
| `review/independent_review`, `review/reviewer_binding` | `verification/review/reviewer_reference` |
