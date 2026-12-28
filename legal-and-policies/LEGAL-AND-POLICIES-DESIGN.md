**Status:** design specification. It is not evidence that anything described here is implemented.

### VIMBAI LEGAL AND POLICIES

### Comprehensive legal governance, contractual obligations, privacy, licensing, regulatory compliance, sovereignty and policy lifecycle architecture

| Property                     | Specification                                                                                      |
| ---------------------------- | -------------------------------------------------------------------------------------------------- |
| Repository                   | Benwellonedge28/Vimbai                                                                             |
| Target directory             | legal-and-policies/                                                                                |
| Master design                | LEGAL-AND-POLICIES-DESIGN.md                                                                       |
| Normative contract           | LEGAL-AND-POLICIES-CONTRACT.md                                                                     |
| Architectural classification | Legal documentation and policy governance                                                          |
| Development strategy         | Expand and reconcile existing documents                                                            |
| Target design readiness      | D4                                                                                                 |
| Verified repository commit   | 23463f55e918025d2b61e64a424156f28836d801                                                           |
| Operating model              | Global, offline-first, self-hosted, federated and sovereign                                        |
| Fundamental requirements     | Legal clarity, privacy, accountability, extensibility, transparency, integrity and non-duplication |

### PART I — EXISTING REPOSITORY BASELINE

### 1\. Verified existing directory

I accessed the repository through the Repository Manager, retrieved the complete recursive directory inventory and read all six existing documents in full.

The [verified repository directory](https://github.com/Benwellonedge28/Vimbai/tree/23463f55e918025d2b61e64a424156f28836d801/legal-and-policies) currently contains:

```text
legal-and-policies/
├── Data_Processing_Agreement.md
├── End_User_License_Agreement.md
├── Privacy_Policy.md
├── Security_Whitepaper.md
├── Service_Level_Agreement.md
└── Terms_of_Service.md
```

| Existing file                 | Size        |
| ----------------------------- | ----------- |
| Data_Processing_Agreement.md  | 617 bytes   |
| End_User_License_Agreement.md | 605 bytes   |
| Privacy_Policy.md             | 1,796 bytes |
| Security_Whitepaper.md        | 1,583 bytes |
| Service_Level_Agreement.md    | 440 bytes   |
| Terms_of_Service.md           | 886 bytes   |
| Total                         | 5,927 bytes |

There are no existing subdirectories within this component.

It is not currently a Rust crate and should not become one merely because its responsibilities are expanded.

### 2\. Verified existing legal provisions

### 2.1 Data Processing Agreement

The existing DPA establishes:

* Applicability to Enterprise and Business customers.

* Processing for the provision of financial management software.

* End-to-end encryption of financial records.

* A claimed inability to read specified encrypted data.

* Third-party infrastructure providers as subprocessors.

* Claims that subprocessors cannot access decryption keys.

The document does not comprehensively establish processing duration, categories of data subjects, documented instructions, international transfers, subprocessor authorisation, audit rights, breach notification, deletion or return obligations.

### 2.2 End User License Agreement

The existing EULA establishes:

* Revocable, non-exclusive and non-transferable licensing.

* Restrictions on reverse engineering and decompilation.

* Restrictions on illegal use.

* Restrictions on circumvention of security mechanisms.

* User ownership of financial data.

* No Vimbai ownership claim over encrypted backups.

The licensing model requires reconciliation with self-hosting, enterprise deployment, independent installations, statutory exceptions, interoperability and applicable repository software licences.

### 2.3 Privacy Policy

The existing Privacy Policy identifies July 2026 as its effective date.

It establishes:

* Privacy-by-design and zero-trust principles.

* On-device encryption of sensitive financial information.

* Claims that Vimbai cannot read financial records, reports, documents or budgets.

* Collection of account identity and subscription status.

* Collection of authentication proofs.

* Storage of encrypted synchronisation data.

* Collection of operational telemetry.

* Bring-your-own-storage support.

* A commitment to permanently purge account metadata and encrypted blobs within 30 days of account deletion.

* A commitment not to sell user data.

These are existing documentary claims. Reading the policy does not independently prove that the application implements them.

### 2.4 Security Whitepaper

The existing whitepaper describes:

* AES-256-GCM encryption.

* TLS 1.3 transport.

* Locally generated encryption keys.

* Device-protected key storage.

* The `.vmb` backup format.

* Backup integrity signatures.

* Multi-factor authentication.

* Biometric authentication through operating-system interfaces.

* RBAC and ABAC authorisation.

* Claims that server-side financial data remains encrypted and unreadable.

Every technical claim must be reconciled with actual implementation and deployment architecture before being published as an established security guarantee.

### 2.5 Service Level Agreement

The existing SLA establishes:

* A 99.9% monthly uptime commitment.

* Applicability to Business, Enterprise and Government plans.

* Offline access during temporary server outages.

* Automatic synchronisation after connectivity returns.

It does not define availability measurement, covered endpoints, exclusions, service credits, incident classification, claim procedures or operator responsibility boundaries.

### 2.6 Terms of Service

The existing Terms of Service establishes:

* Acceptance through use.

* Vimbai's role as financial management software.

* User responsibility for device and recovery phrase security.

* A claim that Vimbai does not possess a master decryption key.

* Restrictions against illegal activity, fraud and infrastructure abuse.

* Enterprise identity-provider responsibilities.

The terms require expansion to address different customer categories, contract formation, applicable law, consumer rights, termination, independent deployments and service-specific responsibilities.

### 3\. Existing strengths

The current documents already provide a useful legal foundation:

* Recognition of user data ownership.

* Privacy-first principles.

* Explicit software licensing.

* Recognition of data-processing responsibilities.

* Offline-first service commitments.

* Security and encryption disclosures.

* Acceptable-use requirements.

* Enterprise authentication responsibilities.

* Service availability commitments.

* Recognition of independently selected storage providers.

These foundations shall be preserved and strengthened.

### 4\. Findings register

The following findings arise from reading the six existing documents. Technical and legal enforceability assessments require further evidence.

| ID       | Finding                                                               | Proposed priority |
| -------- | --------------------------------------------------------------------- | ----------------- |
| LEG-F001 | Flat directory lacks document classification                          | Medium            |
| LEG-F002 | No central legal document register                                    | High              |
| LEG-F003 | Contracting legal entity not clearly identified                       | Critical          |
| LEG-F004 | DPA lacks comprehensive processing obligations                        | High              |
| LEG-F005 | Subprocessor examples lack verified applicability                     | High              |
| LEG-F006 | Absolute encryption claims require implementation evidence            | Critical          |
| LEG-F007 | Thirty-day deletion commitment lacks verified operational evidence    | High              |
| LEG-F008 | SLA lacks measurement and remedy definitions                          | High              |
| LEG-F009 | Existing plan terminology requires reconciliation                     | High              |
| LEG-F010 | No explicit jurisdiction applicability framework                      | High              |
| LEG-F011 | No comprehensive consumer protection provisions                       | High              |
| LEG-F012 | EULA requires reconciliation with repository licensing                | High              |
| LEG-F013 | No explicit self-hosting agreement                                    | High              |
| LEG-F014 | No federated deployment responsibility framework                      | High              |
| LEG-F015 | No comprehensive legal versioning model                               | High              |
| LEG-F016 | No documented acceptance evidence contract                            | High              |
| LEG-F017 | No explicit legal translation governance                              | Medium            |
| LEG-F018 | No comprehensive data subject rights procedures                       | High              |
| LEG-F019 | No documented international transfer framework                        | High              |
| LEG-F020 | No legal document approval lifecycle                                  | High              |
| LEG-F021 | No explicit dispute-resolution framework                              | High              |
| LEG-F022 | No comprehensive termination and exit provisions                      | High              |
| LEG-F023 | No Book-specific legal applicability framework                        | High              |
| LEG-F024 | No distinction between normative policies and explanatory whitepapers | High              |
| LEG-F025 | No documented legal claim verification framework                      | Critical          |
| LEG-F026 | No comprehensive legal retention and preservation framework           | High              |
| LEG-F027 | No explicit accessibility policy                                      | Medium            |
| LEG-F028 | No legal document integrity and publication contract                  | High              |

### PART II — PURPOSE AND ARCHITECTURAL RESPONSIBILITIES

### 5\. Fundamental purpose

The `legal-and-policies/` component shall become Vimbai's authoritative repository for product-level legal agreements, published policies, contractual commitments, regulatory disclosures and their governance.

It shall support the complete legal document lifecycle, from drafting and review to publication, acceptance, amendment, supersession and archival.

Its responsibilities shall include:

* Product and service agreements.

* Software licensing.

* Privacy and data protection.

* Customer and operator responsibilities.

* Consumer protection.

* Intellectual property protection.

* Jurisdiction-specific legal obligations.

* Regulatory disclosures.

* Service-level commitments.

* Subscription and commercial terms.

* Self-hosting and sovereign deployment agreements.

* Federation responsibilities.

* Accessibility commitments.

* Legal document localisation.

* Legal document versioning.

* Legal acceptance requirements.

* Legal preservation and retention.

* Contractual dispute resolution.

* Legal claim verification.

* Policy publication and transparency.

The component shall support legal requirements ranging from an individual using Vimbai entirely offline to international organisations operating independent distributed installations.

### 6\. Architectural position

Applicable legislation, regulations and contractual authority

### Legal and Policies

Agreements · Obligations · Policies · Disclosures

Legal governance

Document authority

Jurisdictional applicability

Publication and versioning

Contractual commitments

Legal verification

Application orchestration and policy integration

Compliance

Security

Identity

Monetization

Audit

Jurisdiction

Documents

Tenancy

Infrastructure

Authoritative financial and persistence components

Financial integrity remains independently enforced

The legal documentation defines obligations. The authoritative application components implement applicable obligations.

### 7\. Non-duplication boundaries

| Component               | Authoritative responsibility             | Legal and Policies responsibility                      |
| ----------------------- | ---------------------------------------- | ------------------------------------------------------ |
| Ledger Core             | Financial recording integrity            | Define legal preservation obligations                  |
| Ledger Services         | Ledger-derived operations                | Establish applicable disclosure requirements           |
| Accounting              | Financial recognition and treatment      | Establish contractual limitations and responsibilities |
| Common Jurisdiction     | Jurisdiction primitives                  | Maintain jurisdiction-specific legal documents         |
| Common Standards        | Standards definitions                    | Reference applicable standards                         |
| Common Contracts        | Computational contract primitives        | Maintain human-readable legal agreements               |
| Common Calendar         | Calendar and time calculations           | Define legal effective-date requirements               |
| Compliance              | Executable compliance assessment         | Define and reference legal obligations                 |
| Security                | Application security enforcement         | Publish security commitments                           |
| Identity                | Authentication and identity              | Define identity-related responsibilities               |
| RBAC                    | Role-based authorisation                 | Define contractual access obligations                  |
| ABAC                    | Attribute-based authorisation            | Define applicable access policies                      |
| Tenancy                 | Organisation and Book isolation          | Define legal relationships and responsibilities        |
| Monetization            | Subscription and entitlement enforcement | Publish subscription terms                             |
| Audit                   | Operational audit evidence               | Define legal evidence requirements                     |
| Documents               | Document lifecycle processing            | Own authoritative legal document content               |
| Data                    | Data governance and management           | Define legal data obligations                          |
| Database                | Persistence and transactions             | Define applicable retention obligations                |
| Offline Sync            | Synchronisation correctness              | Define synchronisation-related disclosures             |
| Intelligence            | Computational intelligence               | Define transparency and usage obligations              |
| Multimodal              | Document and media processing            | Define processing disclosures and permissions          |
| Infrastructure Security | Infrastructure protection                | Define contractual security commitments                |
| Monitoring              | Operational observation                  | Define service-level measurement obligations           |
| Runtime                 | Execution and concurrency                | Define operational commitments                         |
| Application             | Use-case orchestration                   | Consume applicable legal requirements                  |
| UI                      | User interaction                         | Present authoritative legal documents                  |

### 8\. Fundamental legal architecture principle

A legal policy must not become another executable financial engine.

For example, a legal requirement to preserve financial records does not authorise this component to implement record storage, ledger immutability or financial transaction processing.

Similarly, a contractual privacy commitment must be implemented through the authoritative security, data protection and application components.

### PART III — COMPREHENSIVE DIRECTORY STRUCTURE

### 9\. Proposed expanded root structure

```text
legal-and-policies/
├── AGENTS.md
├── README.md
├── CHANGELOG.md
├── LEGAL-AND-POLICIES-DESIGN.md
├── LEGAL-AND-POLICIES-CONTRACT.md
├── RESPONSIBILITY-BOUNDARIES.md
├── DOCUMENT-REGISTER.md
├── LEGAL-AUTHORITY.md
├── PUBLICATION-STATUS.md
│
├── governance/
├── authority/
├── applicability/
├── agreements/
├── terms/
├── privacy/
├── data_protection/
├── security/
├── licensing/
├── intellectual_property/
├── compliance/
├── jurisdictions/
├── regulatory/
├── consumer_protection/
├── subscriptions/
├── service_levels/
├── acceptable_use/
├── accessibility/
├── data_sovereignty/
├── self_hosting/
├── federation/
├── books/
├── organisations/
├── users/
├── third_parties/
├── integrations/
├── disclosures/
├── intelligence/
├── multimodal/
├── liability/
├── disputes/
├── termination/
├── human_rights/
├── ethics/
├── transparency/
├── records/
├── retention/
├── consent/
├── acceptance/
├── publication/
├── notification/
├── localisation/
├── versions/
├── archives/
├── exceptions/
├── incidents/
├── continuity/
├── templates/
├── specifications/
├── contracts/
├── evidence/
├── verification/
├── tests/
├── fixtures/
├── examples/
├── runbooks/
└── docs/
```

The expanded structure shall distinguish between:

| Document classification        | Purpose                                               |
| ------------------------------ | ----------------------------------------------------- |
| Binding agreement              | Establish contractual rights and obligations          |
| Published policy               | Communicate applicable commitments and practices      |
| Regulatory disclosure          | Provide legally required information                  |
| Normative engineering contract | Define how legal requirements integrate with Vimbai   |
| Internal governance document   | Establish review and approval responsibilities        |
| Whitepaper                     | Explain technical architecture and capabilities       |
| Template                       | Provide a controlled starting point for new documents |
| Evidence                       | Demonstrate review, publication or implementation     |
| Historical document            | Preserve previously applicable legal versions         |

A document's location alone shall not determine whether it is legally binding.

### PART IV — LEGAL GOVERNANCE

### 10\. Governance structure

```text
governance/
├── ownership/
│   ├── legal-document-ownership.md
│   ├── policy-ownership.md
│   └── obligation-ownership.md
├── responsibilities/
│   ├── legal-review.md
│   ├── technical-review.md
│   ├── privacy-review.md
│   ├── security-review.md
│   └── publication-responsibility.md
├── approval/
│   ├── approval-authority.md
│   ├── approval-requirements.md
│   ├── delegated-approval.md
│   └── approval-evidence.md
├── changes/
│   ├── material-change.md
│   ├── non-material-change.md
│   ├── emergency-change.md
│   └── regulatory-change.md
└── review/
    ├── periodic-review.md
    ├── independent-review.md
    ├── conflict-of-interest.md
    └── review-completion.md
```

### 11\. Legal authority structure

```text
authority/
├── contracting_entities/
│   ├── legal-entity-identity.md
│   ├── contracting-entity-selection.md
│   └── entity-change.md
├── representatives/
│   ├── authorised-representatives.md
│   ├── organisational-signatories.md
│   └── delegated-authority.md
├── relationships/
│   ├── software-provider.md
│   ├── customer.md
│   ├── independent-operator.md
│   ├── controller.md
│   └── processor.md
└── precedence/
    ├── mandatory-law.md
    ├── negotiated-agreements.md
    ├── general-terms.md
    └── conflict-resolution.md
```

The contracting legal entity shall be explicitly identified for every applicable agreement.

The component shall not assume that the product name, repository owner, software developer and contracting legal entity are legally interchangeable.

Corporate constitutions, shareholder arrangements, family trusts and foundation governance documents shall remain with their respective legal entities rather than becoming ordinary product terms.

### 12\. Legal applicability structure

```text
applicability/
├── dimensions/
│   ├── jurisdiction.md
│   ├── customer-category.md
│   ├── book-type.md
│   ├── service-capability.md
│   ├── deployment-model.md
│   ├── contracting-entity.md
│   └── effective-period.md
├── resolution/
│   ├── applicable-document-set.md
│   ├── overlapping-obligations.md
│   ├── negotiated-variations.md
│   └── mandatory-rights.md
├── exceptions/
│   ├── statutory-exceptions.md
│   ├── contractual-exceptions.md
│   └── applicability-exclusions.md
└── verification/
    ├── missing-applicable-document.md
    ├── conflicting-obligations.md
    └── incorrect-jurisdiction.md
```

Legal applicability must consider the actual contractual relationship, service, jurisdiction and relevant legislation.

It must not rely exclusively on an IP address, device location, language or currency.

### PART V — LEGAL AGREEMENTS

### 13\. Agreements structure

```text
agreements/
├── data_processing/
│   ├── Data_Processing_Agreement.md
│   ├── annexes/
│   │   ├── processing-description.md
│   │   ├── data-subject-categories.md
│   │   ├── personal-data-categories.md
│   │   ├── processing-duration.md
│   │   └── security-measures.md
│   ├── instructions/
│   │   ├── documented-instructions.md
│   │   └── unlawful-instructions.md
│   ├── subprocessors/
│   │   ├── authorisation.md
│   │   ├── notification.md
│   │   └── objection-rights.md
│   └── obligations/
│       ├── confidentiality.md
│       ├── assistance.md
│       ├── breach-notification.md
│       ├── audit-rights.md
│       └── deletion-or-return.md
├── enterprise/
│   ├── enterprise-service-agreement.md
│   ├── order-form.md
│   └── negotiated-addenda.md
├── government/
│   ├── government-service-agreement.md
│   ├── public-procurement.md
│   └── public-sector-addenda.md
├── institutional/
│   ├── institutional-agreement.md
│   └── international-organisation-addenda.md
├── confidentiality/
│   ├── mutual-confidentiality.md
│   └── confidential-information.md
├── partnerships/
│   ├── partnership-agreement.md
│   └── partner-responsibilities.md
└── service_provision/
    ├── professional-services.md
    ├── implementation-services.md
    ├── support-services.md
    └── managed-services.md
```

These agreements are proposed document categories, not assertions that every listed commercial service already exists.

### 14\. Data processing requirements

The existing DPA shall be expanded to establish applicable:

* Controller and processor relationships.

* Subject matter and duration of processing.

* Nature and purpose of processing.

* Categories of personal information.

* Categories of affected individuals.

* Documented processing instructions.

* Confidentiality requirements.

* Technical and organisational safeguards.

* Subprocessor responsibilities.

* International transfer safeguards.

* Data subject rights assistance.

* Incident notification.

* Data return and deletion.

* Audit and verification rights.

A single universal DPA must not incorrectly classify every Vimbai installation as a processor relationship.

For example, an independent operator may assume controller or processor responsibilities depending on its actual activities.

### PART VI — TERMS OF SERVICE

### 15\. Terms structure

```text
terms/
├── Terms_of_Service.md
├── general/
│   ├── definitions.md
│   ├── scope-of-service.md
│   ├── eligibility.md
│   ├── contract-formation.md
│   ├── user-responsibilities.md
│   └── provider-responsibilities.md
├── account/
│   ├── account-creation.md
│   ├── account-security.md
│   ├── account-recovery.md
│   ├── account-delegation.md
│   └── account-closure.md
├── services/
│   ├── local-operation.md
│   ├── hosted-operation.md
│   ├── synchronisation.md
│   ├── storage.md
│   └── support.md
├── customer_categories/
│   ├── consumers.md
│   ├── businesses.md
│   ├── organisations.md
│   ├── governments.md
│   └── independent-operators.md
├── changes/
│   ├── service-changes.md
│   ├── terms-changes.md
│   └── material-change-notification.md
└── special_provisions/
    ├── third-party-services.md
    ├── organisational-authority.md
    ├── enterprise-sso.md
    └── mandatory-statutory-rights.md
```

The Terms of Service shall clearly distinguish the responsibilities of Vimbai, individual users, organisational administrators and independent operators.

Terms shall not misrepresent software-generated financial information as professional certification or regulated professional advice.

### PART VII — PRIVACY

### 16\. Privacy structure

```text
privacy/
├── Privacy_Policy.md
├── principles/
│   ├── privacy-by-design.md
│   ├── privacy-by-default.md
│   ├── data-minimisation.md
│   ├── purpose-limitation.md
│   └── user-control.md
├── data_categories/
│   ├── account-data.md
│   ├── identity-data.md
│   ├── financial-data.md
│   ├── organisational-data.md
│   ├── document-data.md
│   ├── device-data.md
│   ├── authentication-data.md
│   ├── subscription-data.md
│   └── operational-data.md
├── collection/
│   ├── directly-provided-data.md
│   ├── automatically-collected-data.md
│   ├── imported-data.md
│   └── third-party-data.md
├── processing/
│   ├── local-processing.md
│   ├── hosted-processing.md
│   ├── synchronisation-processing.md
│   └── optional-processing.md
├── telemetry/
│   ├── diagnostic-data.md
│   ├── crash-reports.md
│   ├── usage-metrics.md
│   ├── telemetry-preferences.md
│   └── anonymisation-claims.md
├── cookies/
│   ├── essential-cookies.md
│   ├── optional-cookies.md
│   └── cookie-notice.md
├── sensitive_data/
│   ├── biometric-information.md
│   ├── financial-information.md
│   ├── identity-documents.md
│   └── special-category-data.md
├── children/
│   ├── age-applicability.md
│   ├── parental-authority.md
│   └── child-data-protection.md
├── sharing/
│   ├── authorised-disclosure.md
│   ├── third-party-sharing.md
│   ├── organisational-sharing.md
│   └── legal-disclosure.md
├── user_rights/
│   ├── access.md
│   ├── correction.md
│   ├── deletion.md
│   ├── restriction.md
│   ├── objection.md
│   └── portability.md
└── notices/
    ├── layered-privacy-notice.md
    ├── feature-specific-notices.md
    └── privacy-contact.md
```

### 17\. Deployment-specific privacy

The existing Privacy Policy contains absolute statements about server-side inability to read financial information.

The expanded design shall distinguish actual processing environments.

| Deployment model          | Required disclosure                                            |
| ------------------------- | -------------------------------------------------------------- |
| Local-only                | What remains exclusively on the device                         |
| Encrypted synchronisation | What is encrypted, transmitted and visible as metadata         |
| Hosted application        | What hosted processes can access                               |
| Self-hosted               | What the independent operator can access                       |
| Federated                 | What information is exchanged with authorised peers            |
| External storage          | What the storage provider receives                             |
| Organisational            | What authorised organisational administrators can access       |
| Multimodal processing     | Where source documents and extracted information are processed |

Vimbai shall not publish universal encryption or confidentiality guarantees unless those guarantees are demonstrated across the stated scope.

### PART VIII — DATA PROTECTION

### 18\. Data protection structure

```text
data_protection/
├── roles/
│   ├── controller.md
│   ├── joint-controller.md
│   ├── processor.md
│   └── subprocessor.md
├── lawful_processing/
│   ├── consent.md
│   ├── contractual-necessity.md
│   ├── legal-obligation.md
│   ├── legitimate-interests.md
│   └── other-applicable-bases.md
├── assessments/
│   ├── privacy-impact-assessment.md
│   ├── data-protection-impact-assessment.md
│   ├── legitimate-interest-assessment.md
│   └── transfer-impact-assessment.md
├── processing_records/
│   ├── processing-activity-register.md
│   ├── processing-purpose.md
│   └── processing-recipient.md
├── data_subject_requests/
│   ├── request-receipt.md
│   ├── identity-verification.md
│   ├── request-assessment.md
│   ├── response-obligations.md
│   └── refusal-and-exceptions.md
├── international_transfers/
│   ├── transfer-applicability.md
│   ├── transfer-safeguards.md
│   ├── contractual-transfer-mechanisms.md
│   └── transfer-restrictions.md
├── breaches/
│   ├── breach-assessment.md
│   ├── regulator-notification.md
│   ├── affected-person-notification.md
│   └── breach-records.md
└── oversight/
    ├── privacy-officer.md
    ├── supervisory-authority.md
    └── complaints.md
```

Applicable legal bases, response deadlines and notification obligations must be determined under the relevant law.

The component shall not assume that consent is required for every processing activity or that consent can override mandatory legal restrictions.

### PART IX — SECURITY POLICIES

### 19\. Security structure

```text
security/
├── whitepapers/
│   ├── Security_Whitepaper.md
│   ├── encryption-architecture.md
│   ├── identity-architecture.md
│   └── authorisation-architecture.md
├── commitments/
│   ├── confidentiality.md
│   ├── integrity.md
│   ├── availability.md
│   ├── recoverability.md
│   └── security-assurance.md
├── encryption/
│   ├── encryption-at-rest.md
│   ├── encryption-in-transit.md
│   ├── end-to-end-encryption.md
│   └── encryption-scope.md
├── key_responsibilities/
│   ├── user-controlled-keys.md
│   ├── organisational-keys.md
│   ├── recovery-responsibilities.md
│   └── key-loss-disclosures.md
├── access/
│   ├── user-access.md
│   ├── administrator-access.md
│   ├── support-access.md
│   └── emergency-access.md
├── vulnerability_disclosure/
│   ├── responsible-disclosure.md
│   ├── reporting-channel.md
│   ├── coordinated-disclosure.md
│   └── researcher-safe-harbour.md
└── assurance/
    ├── security-claim-register.md
    ├── independent-assessment.md
    ├── certification-disclosures.md
    └── known-limitations.md
```

The security whitepaper shall remain an explanatory document.

It shall not independently define cryptographic algorithms, authentication protocols or security enforcement mechanisms that compete with the authoritative implementation.

### 20\. Security claim verification

| Existing claim                     | Required verification                         |
| ---------------------------------- | --------------------------------------------- |
| AES-256-GCM                        | Actual cryptographic implementation and scope |
| TLS 1.3                            | Supported transport configuration             |
| Locally generated keys             | Key-generation implementation                 |
| No master decryption key           | Key custody and recovery architecture         |
| Device-protected keys              | Platform-specific implementation              |
| No raw biometric storage           | Authentication implementation and telemetry   |
| Signed .vmb backups                | Backup format and integrity verification      |
| MFA                                | Applicable enforcement paths                  |
| RBAC and ABAC                      | Actual authorisation behaviour                |
| Servers cannot read financial data | Deployment-specific data flow and key access  |

Unverified security claims shall be marked as pending verification rather than presented as established guarantees.

### PART X — LICENSING AND INTELLECTUAL PROPERTY

### 21\. Licensing structure

```text
licensing/
├── end_user/
│   ├── End_User_License_Agreement.md
│   ├── permitted-use.md
│   ├── licence-restrictions.md
│   └── statutory-exceptions.md
├── deployment/
│   ├── local-installation.md
│   ├── organisational-installation.md
│   ├── self-hosted-installation.md
│   └── distributed-installation.md
├── commercial/
│   ├── commercial-use.md
│   ├── enterprise-licensing.md
│   └── negotiated-licensing.md
├── distribution/
│   ├── authorised-distribution.md
│   ├── redistribution.md
│   └── application-marketplaces.md
├── third_party/
│   ├── dependency-licences.md
│   ├── attribution-obligations.md
│   ├── licence-notices.md
│   └── licence-compatibility.md
└── lifecycle/
    ├── licence-activation.md
    ├── licence-expiration.md
    ├── licence-revocation.md
    └── post-termination-rights.md
```

The existing EULA must be reconciled with the repository's authoritative software licence.

A product agreement must not silently override rights already granted under an applicable third-party or open-source licence.

### 22\. Intellectual property structure

```text
intellectual_property/
├── ownership/
│   ├── software-ownership.md
│   ├── documentation-ownership.md
│   ├── user-content-ownership.md
│   └── financial-data-rights.md
├── trademarks/
│   ├── trademark-policy.md
│   ├── brand-usage.md
│   └── authorised-representation.md
├── contributions/
│   ├── contribution-rights.md
│   ├── contributor-agreements.md
│   └── third-party-contributions.md
├── interoperability/
│   ├── independent-integrations.md
│   ├── interface-usage.md
│   └── lawful-interoperability.md
└── protection/
    ├── infringement-reporting.md
    ├── intellectual-property-complaints.md
    └── infringement-response.md
```

Vimbai shall distinguish software intellectual property from customer information and financial records.

Ownership of the software shall not automatically confer ownership of the data processed through it.

### PART XI — COMPLIANCE AND REGULATORY GOVERNANCE

### 23\. Compliance structure

```text
compliance/
├── obligations/
│   ├── obligation-register.md
│   ├── statutory-obligations.md
│   ├── regulatory-obligations.md
│   └── contractual-obligations.md
├── applicability/
│   ├── product-applicability.md
│   ├── service-applicability.md
│   ├── customer-applicability.md
│   └── deployment-applicability.md
├── standards/
│   ├── accounting-standards-disclosures.md
│   ├── security-standards-disclosures.md
│   ├── privacy-standards-disclosures.md
│   └── accessibility-standards-disclosures.md
├── assessments/
│   ├── legal-gap-assessment.md
│   ├── compliance-claim-assessment.md
│   └── contractual-compliance-assessment.md
├── assurance/
│   ├── certification-register.md
│   ├── independent-assurance.md
│   └── certification-expiration.md
└── changes/
    ├── regulatory-change-assessment.md
    ├── obligation-reconciliation.md
    └── implementation-impact.md
```

The Compliance crate shall remain responsible for executable compliance evaluation.

This directory shall define the legal obligations and evidence requirements consumed by that component.

### 24\. Regulatory structure

```text
regulatory/
├── classification/
│   ├── software-provider-classification.md
│   ├── hosted-service-classification.md
│   ├── data-processing-classification.md
│   └── regulated-activity-boundaries.md
├── authorities/
│   ├── regulatory-authority-register.md
│   ├── supervisory-relationships.md
│   └── regulatory-communications.md
├── registrations/
│   ├── registration-applicability.md
│   ├── registration-evidence.md
│   └── renewal-requirements.md
├── sectors/
│   ├── financial-institutions.md
│   ├── insurance.md
│   ├── pensions.md
│   ├── public-sector.md
│   ├── nonprofit-organisations.md
│   └── regulated-enterprises.md
├── reporting/
│   ├── regulatory-disclosures.md
│   ├── mandatory-notifications.md
│   └── regulatory-information-requests.md
└── restrictions/
    ├── territorial-restrictions.md
    ├── export-control-applicability.md
    ├── sanctions-applicability.md
    └── restricted-service-provision.md
```

Vimbai must not claim regulatory approval, certification or statutory compliance merely because it provides software capabilities relevant to a regulated activity.

### PART XII — GLOBAL JURISDICTIONAL ARCHITECTURE

### 25\. Jurisdictions structure

```text
jurisdictions/
├── global/
│   ├── general-legal-framework.md
│   ├── international-contracts.md
│   ├── mandatory-rights.md
│   └── cross-border-obligations.md
├── africa/
│   ├── regional/
│   │   ├── african-union.md
│   │   ├── sadc.md
│   │   ├── comesa.md
│   │   ├── eac.md
│   │   └── ecowas.md
│   ├── zimbabwe/
│   │   ├── jurisdiction-profile.md
│   │   ├── data-protection/
│   │   ├── consumer-protection/
│   │   ├── electronic-contracts/
│   │   ├── intellectual-property/
│   │   ├── regulatory/
│   │   └── local-addenda/
│   ├── south_africa/
│   ├── botswana/
│   ├── zambia/
│   ├── mozambique/
│   ├── kenya/
│   ├── nigeria/
│   └── additional_jurisdictions/
├── europe/
│   ├── european_union/
│   │   ├── regional-profile.md
│   │   ├── data-protection/
│   │   ├── consumer-protection/
│   │   ├── digital-services/
│   │   └── member-state-addenda/
│   ├── united_kingdom/
│   ├── switzerland/
│   └── additional_jurisdictions/
├── asia/
│   ├── regional/
│   ├── china/
│   ├── india/
│   ├── japan/
│   ├── singapore/
│   └── additional_jurisdictions/
├── middle_east/
│   ├── regional/
│   └── national_jurisdictions/
├── north_america/
│   ├── united_states/
│   │   ├── federal/
│   │   ├── states/
│   │   └── territories/
│   ├── canada/
│   │   ├── federal/
│   │   └── provinces/
│   ├── mexico/
│   └── additional_jurisdictions/
├── south_america/
│   ├── regional/
│   ├── brazil/
│   ├── argentina/
│   └── additional_jurisdictions/
├── oceania/
│   ├── australia/
│   ├── new_zealand/
│   └── additional_jurisdictions/
├── international/
│   ├── treaties/
│   ├── international-organisations/
│   ├── diplomatic-status/
│   └── cross-border-disputes/
└── templates/
    ├── jurisdiction-profile.template.md
    ├── legal-obligation.template.md
    └── jurisdiction-addendum.template.md
```

This hierarchy is illustrative and extensible. It is not a claim that the legal requirements of the listed jurisdictions have already been researched or satisfied.

### 26\. Standard jurisdiction package

Each supported jurisdiction shall follow a consistent structure.

```text
<jurisdiction>/
├── README.md
├── jurisdiction-profile.md
├── legal-source-register.md
├── applicability.md
├── obligations/
│   ├── privacy.md
│   ├── consumer-protection.md
│   ├── electronic-contracts.md
│   ├── accessibility.md
│   ├── records-retention.md
│   └── regulatory-disclosures.md
├── agreements/
│   ├── terms-addendum.md
│   ├── privacy-addendum.md
│   └── data-processing-addendum.md
├── restrictions/
│   ├── mandatory-provisions.md
│   └── prohibited-provisions.md
├── review/
│   ├── legal-review.md
│   ├── source-verification.md
│   └── effective-date-review.md
└── evidence/
    ├── applicability-evidence.md
    └── approval-evidence.md
```

### 27\. Jurisdiction extensibility

Global legal document foundation

Common terms, privacy and contractual obligations

Zimbabwe

Applicable legal addendaLocal obligationsLegal review

European Union

Applicable legal addendaLocal obligationsLegal review

New jurisdiction

Applicable legal addendaLocal obligationsLegal review

Applicable document set

Global foundation plus applicable, reviewed variations

Adding another jurisdiction shall not require rewriting the entire legal architecture.

Common Jurisdiction shall remain authoritative for jurisdiction identifiers and computational primitives. Legal and Policies shall maintain the actual legal content and references.

### PART XIII — CONSUMER PROTECTION

### 28\. Consumer protection structure

```text
consumer_protection/
├── rights/
│   ├── statutory-consumer-rights.md
│   ├── transparent-information.md
│   ├── fair-contractual-terms.md
│   └── non-waivable-rights.md
├── purchasing/
│   ├── pre-contract-information.md
│   ├── price-disclosure.md
│   ├── subscription-disclosure.md
│   └── purchase-confirmation.md
├── cancellation/
│   ├── cancellation-rights.md
│   ├── cooling-off-periods.md
│   └── cancellation-procedures.md
├── remedies/
│   ├── refunds.md
│   ├── defective-service.md
│   ├── service-nonconformity.md
│   └── statutory-remedies.md
└── complaints/
    ├── complaint-submission.md
    ├── complaint-handling.md
    ├── escalation.md
    └── external-redress.md
```

Contractual terms shall not remove mandatory consumer protections.

Applicable cancellation periods, refund rights and remedies shall be jurisdiction-specific where required.

### PART XIV — SUBSCRIPTIONS AND COMMERCIAL TERMS

### 29\. Subscriptions structure

```text
subscriptions/
├── general/
│   ├── subscription-terms.md
│   ├── service-entitlements.md
│   ├── subscription-scope.md
│   └── subscription-ownership.md
├── free_services/
│   ├── free-service-terms.md
│   ├── capability-disclosures.md
│   └── storage-disclosures.md
├── paid_services/
│   ├── paid-service-terms.md
│   ├── subscription-periods.md
│   └── applicable-charges.md
├── trials/
│   ├── trial-applicability.md
│   ├── trial-commencement.md
│   ├── trial-expiration.md
│   └── trial-conversion.md
├── renewals/
│   ├── automatic-renewal.md
│   ├── manual-renewal.md
│   └── renewal-notification.md
├── changes/
│   ├── upgrades.md
│   ├── downgrades.md
│   ├── price-changes.md
│   └── entitlement-changes.md
├── cancellation/
│   ├── subscription-cancellation.md
│   ├── expiration.md
│   └── post-subscription-access.md
├── refunds/
│   ├── refund-policy.md
│   ├── statutory-refunds.md
│   └── refund-exceptions.md
└── book_specific/
    ├── personal/
    ├── household/
    ├── community/
    ├── sole_trader/
    ├── company/
    └── additional_books/
```

### 30\. Reconciliation with Vimbai's commercial model

The legal framework shall accommodate the previously established commercial requirements:

| Requirement                                    | Legal treatment                          |
| ---------------------------------------------- | ---------------------------------------- |
| Personal Basic is free                         | Free-service terms                       |
| Personal Basic has no managed cloud storage    | Explicit storage disclosure              |
| Personal Basic excludes budgeting and analysis | Capability disclosure                    |
| Personal paid plans start at $3/month          | Reference the approved pricing catalogue |
| Personal has no free trial                     | Book-specific trial exclusion            |
| Applicable other Books may offer trials        | Book-specific trial terms                |
| Subscription options are Book-contextual       | Context-specific contractual disclosure  |
| Additional Books can be introduced             | Independent legal addenda                |

The Monetization component remains authoritative for actual prices, available plans, entitlements and trial eligibility.

Legal documents shall reference approved commercial configurations rather than maintain a competing pricing engine or entitlement catalogue.

A historical purchase must nevertheless preserve evidence of the price and terms applicable at the time of contracting.

### PART XV — SERVICE LEVEL AGREEMENTS

### 31\. Service levels structure

```text
service_levels/
├── agreements/
│   ├── Service_Level_Agreement.md
│   ├── hosted-service-sla.md
│   ├── enterprise-sla.md
│   └── negotiated-sla.md
├── objectives/
│   ├── availability-objectives.md
│   ├── response-time-objectives.md
│   ├── support-objectives.md
│   └── recovery-objectives.md
├── measurement/
│   ├── measurement-period.md
│   ├── covered-service-boundary.md
│   ├── availability-calculation.md
│   ├── incident-duration.md
│   └── measurement-authority.md
├── exclusions/
│   ├── scheduled-maintenance.md
│   ├── customer-controlled-infrastructure.md
│   ├── independent-operator-failures.md
│   └── legally-permitted-exclusions.md
├── remedies/
│   ├── service-credits.md
│   ├── claim-procedure.md
│   ├── repeated-service-failure.md
│   └── contractual-remedies.md
└── evidence/
    ├── availability-evidence.md
    ├── incident-evidence.md
    └── service-level-reporting.md
```

### 32\. Existing 99.9% availability commitment

The existing SLA states a monthly availability commitment of 99.9%.

The following illustrates the downtime budget implied by different availability commitments.

### Monthly SLA downtime calculator

Measurement period

28 days30 days31 days

Availability commitment

99%

99.9% — existing documented commitment

99.95%

99.99%

99.999%

Maximum downtime before exclusions

### 43.20 minutes

Illustrative contractual calculation, not measured Vimbai availability.

The SLA shall distinguish:

* Hosted service availability.

* Local application availability.

* Synchronisation availability.

* Independent operator infrastructure availability.

* Support response commitments.

* Disaster recovery objectives.

Offline operation must not be used to conceal an outage of a contracted hosted service.

The Monitoring component shall supply authoritative operational measurements. Legal and Policies shall establish the contractual interpretation of those measurements.

### PART XVI — ACCEPTABLE USE AND ACCESSIBILITY

### 33\. Acceptable use structure

```text
acceptable_use/
├── policy/
│   ├── acceptable-use-policy.md
│   ├── permitted-use.md
│   └── prohibited-use.md
├── abuse/
│   ├── infrastructure-abuse.md
│   ├── unauthorised-access.md
│   ├── malicious-activity.md
│   ├── fraud.md
│   └── rights-infringement.md
├── reporting/
│   ├── abuse-reporting.md
│   ├── complaint-assessment.md
│   └── supporting-evidence.md
├── enforcement/
│   ├── proportionate-enforcement.md
│   ├── service-restriction.md
│   ├── suspension.md
│   └── emergency-intervention.md
└── appeals/
    ├── enforcement-notification.md
    ├── appeal-procedure.md
    └── restoration-of-access.md
```

Acceptable-use enforcement shall respect applicable law, contractual authority, proportionality and user data rights.

A service restriction must not automatically become a financial record deletion mechanism.

### 34\. Accessibility structure

```text
accessibility/
├── commitments/
│   ├── accessibility-policy.md
│   ├── equal-access.md
│   └── reasonable-accommodation.md
├── standards/
│   ├── accessibility-standard-applicability.md
│   ├── conformance-disclosure.md
│   └── known-limitations.md
├── documents/
│   ├── accessible-legal-documents.md
│   ├── plain-language-notices.md
│   └── alternative-formats.md
├── support/
│   ├── accessibility-feedback.md
│   └── accessibility-assistance.md
└── review/
    ├── accessibility-assessment.md
    └── accessibility-improvement.md
```

Accessibility implementation remains the responsibility of the UI and other relevant application components.

### PART XVII — DATA SOVEREIGNTY

### 35\. Data sovereignty structure

```text
data_sovereignty/
├── ownership/
│   ├── individual-data-rights.md
│   ├── organisational-data-rights.md
│   ├── shared-data-rights.md
│   └── third-party-data-rights.md
├── residency/
│   ├── storage-location.md
│   ├── processing-location.md
│   ├── backup-location.md
│   └── telemetry-location.md
├── jurisdiction/
│   ├── applicable-data-law.md
│   ├── conflicting-legal-obligations.md
│   └── extraterritorial-requests.md
├── cross_border/
│   ├── international-transfer.md
│   ├── authorised-data-exchange.md
│   └── territorial-restrictions.md
├── administrative_access/
│   ├── operator-access.md
│   ├── provider-access.md
│   ├── lawful-access.md
│   └── access-transparency.md
└── independence/
    ├── independent-installations.md
    ├── data-portability.md
    ├── provider-independence.md
    └── service-exit.md
```

Users and organisations shall retain applicable rights over their information.

Data ownership, privacy rights, intellectual property rights and statutory recordkeeping duties shall be distinguished rather than treated as identical legal concepts.

### PART XVIII — SELF-HOSTING

### 36\. Self-hosting structure

```text
self_hosting/
├── agreements/
│   ├── self-hosting-agreement.md
│   ├── independent-operator-agreement.md
│   └── deployment-addendum.md
├── licensing/
│   ├── installation-rights.md
│   ├── internal-use.md
│   └── authorised-service-provision.md
├── operator_responsibilities/
│   ├── infrastructure-operation.md
│   ├── infrastructure-security.md
│   ├── backup-and-recovery.md
│   ├── software-maintenance.md
│   └── regulatory-responsibility.md
├── data_responsibilities/
│   ├── controller-processor-roles.md
│   ├── data-access.md
│   ├── data-retention.md
│   └── data-deletion.md
├── support/
│   ├── supported-configurations.md
│   ├── support-boundaries.md
│   └── independent-operation.md
└── termination/
    ├── licence-termination.md
    ├── data-preservation.md
    └── installation-retirement.md
```

### 37\. Shared responsibility model

| Responsibility               | Hosted service                 | Independent self-hosting                        |
| ---------------------------- | ------------------------------ | ----------------------------------------------- |
| Software correctness         | Software provider              | Software provider within applicable commitments |
| Infrastructure operation     | Hosted operator                | Independent operator                            |
| Infrastructure security      | Hosted operator                | Independent operator                            |
| User credentials             | Shared responsibility          | Shared responsibility                           |
| Database maintenance         | Hosted operator                | Independent operator                            |
| Data protection roles        | Actual processing relationship | Actual processing relationship                  |
| Backups                      | Contracted responsibility      | Operator unless otherwise agreed                |
| Local regulatory obligations | Applicable parties             | Applicable parties                              |
| Software updates             | Provider and operator          | Provider and independent operator               |
| Incident notification        | Applicable responsible party   | Applicable responsible party                    |

These responsibilities shall be refined according to the actual service agreement and applicable law.

Self-hosting shall not automatically transfer every software-related responsibility away from the software provider.

### PART XIX — FEDERATION

### 38\. Federation structure

```text
federation/
├── agreements/
│   ├── federation-participation-agreement.md
│   ├── peer-operator-agreement.md
│   └── data-exchange-agreement.md
├── authority/
│   ├── independent-legal-authority.md
│   ├── peer-authorisation.md
│   └── delegated-responsibilities.md
├── exchange/
│   ├── authorised-information-exchange.md
│   ├── exchange-purpose.md
│   ├── confidentiality.md
│   └── cross-border-exchange.md
├── responsibilities/
│   ├── originating-operator.md
│   ├── receiving-operator.md
│   ├── participating-organisation.md
│   └── incident-coordination.md
└── withdrawal/
    ├── federation-withdrawal.md
    ├── peer-revocation.md
    └── post-withdrawal-obligations.md
```

Federated installations shall preserve their respective legal and administrative independence.

Participation in a federation shall not automatically authorise unrestricted access to another installation's data.

The federation and synchronisation components remain responsible for technical exchange and conflict resolution.

### PART XX — BOOK-SPECIFIC LEGAL ARCHITECTURE

### 39\. Books structure

```text
books/
├── common/
│   ├── book-legal-framework.md
│   ├── book-ownership.md
│   ├── book-administration.md
│   ├── book-data-rights.md
│   ├── shared-access.md
│   └── book-termination.md
├── personal/
│   ├── personal-terms.md
│   ├── personal-privacy-addendum.md
│   ├── personal-subscription-addendum.md
│   └── personal-data-rights.md
├── household/
│   ├── household-terms.md
│   ├── household-membership.md
│   ├── shared-financial-information.md
│   └── household-member-withdrawal.md
├── community/
│   ├── community-terms.md
│   ├── community-membership.md
│   ├── administrator-responsibilities.md
│   ├── member-privacy.md
│   ├── shared-records.md
│   └── community-dissolution.md
├── sole_trader/
│   ├── sole-trader-terms.md
│   ├── business-data.md
│   └── business-records-retention.md
├── company/
│   ├── company-terms.md
│   ├── corporate-authority.md
│   ├── employee-access.md
│   ├── organisational-data.md
│   └── company-termination.md
├── future_categories/
│   ├── nonprofit/
│   ├── institutional/
│   ├── government/
│   └── international_organisation/
└── extensions/
    ├── book-legal-extension-contract.md
    ├── book-applicability-template.md
    └── book-addendum-template.md
```

The five initial Book categories are Personal, Household, Community, Sole Trader and Company. Additional categories remain subject to actual product registration and approval.

### 40\. Book extensibility principle

Common legal foundation

General terms · Privacy · Licensing · Data rights

Personal

Applicable legal addendum

Household

Applicable legal addendum

Community

Applicable legal addendum

Sole Trader

Applicable legal addendum

Company

Applicable legal addendum

Additional Book

Applicable legal addendum

Adding a Book shall require only:

* Establishing its applicable legal relationships.

* Identifying additional obligations.

* Authoring necessary legal addenda.

* Registering document applicability.

* Completing legal and technical review.

* Publishing the approved documents.

Existing Book agreements shall not be rewritten unless the new Book exposes a genuine shared legal deficiency.

### PART XXI — ORGANISATIONS AND USERS

### 41\. Organisations structure

```text
organisations/
├── authority/
│   ├── organisational-representation.md
│   ├── administrator-authority.md
│   ├── delegated-authority.md
│   └── authority-revocation.md
├── membership/
│   ├── member-responsibilities.md
│   ├── employee-responsibilities.md
│   ├── contractor-access.md
│   └── membership-termination.md
├── governance/
│   ├── organisational-data-governance.md
│   ├── internal-policy-responsibility.md
│   └── organisational-accountability.md
├── records/
│   ├── organisational-record-ownership.md
│   ├── shared-record-preservation.md
│   └── former-member-access.md
└── lifecycle/
    ├── organisational-registration.md
    ├── organisational-restructuring.md
    ├── organisational-dissolution.md
    └── legal-successorship.md
```

### 42\. Users structure

```text
users/
├── eligibility/
│   ├── legal-capacity.md
│   ├── age-requirements.md
│   └── representative-capacity.md
├── responsibilities/
│   ├── accurate-information.md
│   ├── credential-protection.md
│   ├── authorised-use.md
│   └── lawful-data-processing.md
├── rights/
│   ├── information-access.md
│   ├── privacy-rights.md
│   ├── data-portability.md
│   └── complaint-rights.md
└── lifecycle/
    ├── registration.md
    ├── account-recovery.md
    ├── incapacity.md
    ├── deceased-user.md
    └── account-closure.md
```

The legal framework shall distinguish an individual user from an organisational representative.

An administrator accepting an organisational agreement must have applicable authority to do so.

### PART XXII — THIRD PARTIES AND INTEGRATIONS

### 43\. Third-party structure

```text
third_parties/
├── subprocessors/
│   ├── subprocessor-register.md
│   ├── subprocessor-approval.md
│   ├── subprocessor-changes.md
│   └── subprocessor-obligations.md
├── storage_providers/
│   ├── external-storage-policy.md
│   ├── bring-your-own-storage.md
│   └── provider-responsibilities.md
├── infrastructure_providers/
│   ├── hosting-provider-disclosures.md
│   ├── infrastructure-responsibilities.md
│   └── data-location-disclosures.md
├── identity_providers/
│   ├── external-identity-provider.md
│   ├── enterprise-sso.md
│   └── identity-provider-responsibilities.md
└── assurance/
    ├── provider-due-diligence.md
    ├── provider-risk-disclosure.md
    └── provider-termination.md
```

The existing DPA names example infrastructure providers. The expanded subprocessor register shall distinguish actual contracted providers from examples or supported integrations.

### 44\. Integrations structure

```text
integrations/
├── external/
│   ├── external-integration-terms.md
│   ├── integration-authorisation.md
│   ├── integration-data-sharing.md
│   └── integration-revocation.md
├── developers/
│   ├── developer-terms.md
│   ├── api-usage-policy.md
│   ├── integration-distribution.md
│   └── developer-responsibilities.md
├── application/
│   ├── APPLICATION-INTEGRATION.md
│   ├── IDENTITY-INTEGRATION.md
│   ├── TENANCY-INTEGRATION.md
│   └── BOOKS-INTEGRATION.md
├── domains/
│   ├── COMPLIANCE-INTEGRATION.md
│   ├── SECURITY-INTEGRATION.md
│   ├── AUDIT-INTEGRATION.md
│   ├── DATA-INTEGRATION.md
│   └── MONETIZATION-INTEGRATION.md
├── common/
│   ├── JURISDICTION-INTEGRATION.md
│   ├── STANDARDS-INTEGRATION.md
│   └── CONTRACTS-INTEGRATION.md
├── platform/
│   ├── DOCUMENTS-INTEGRATION.md
│   ├── NOTIFICATIONS-INTEGRATION.md
│   ├── OFFLINE-SYNC-INTEGRATION.md
│   └── EVENTS-INTEGRATION.md
└── infrastructure/
    ├── MONITORING-INTEGRATION.md
    ├── SECURITY-INTEGRATION.md
    ├── SELF-HOSTING-INTEGRATION.md
    └── RECOVERY-INTEGRATION.md
```

Integration contracts referring to proposed components shall remain provisional until their actual interfaces have been verified.

### PART XXIII — DISCLOSURES, INTELLIGENCE AND MULTIMODAL PROCESSING

### 45\. Disclosures structure

```text
disclosures/
├── financial/
│   ├── financial-information-disclaimer.md
│   ├── accounting-output-disclosure.md
│   ├── valuation-disclosure.md
│   ├── forecasting-disclosure.md
│   └── professional-advice-boundary.md
├── technical/
│   ├── supported-capabilities.md
│   ├── known-limitations.md
│   ├── experimental-features.md
│   └── compatibility-limitations.md
├── commercial/
│   ├── service-availability.md
│   ├── subscription-disclosures.md
│   └── additional-service-disclosures.md
└── operational/
    ├── maintenance-disclosures.md
    ├── service-interruptions.md
    └── feature-retirement.md
```

Financial disclosures shall not weaken the obligation to implement correct financial calculations.

A disclaimer is not a substitute for engineering correctness.

### 46\. Intelligence structure

```text
intelligence/
├── transparency/
│   ├── automated-analysis-disclosure.md
│   ├── recommendation-disclosure.md
│   └── explanation-rights.md
├── processing/
│   ├── local-intelligence.md
│   ├── hosted-intelligence.md
│   └── external-model-processing.md
├── safeguards/
│   ├── human-oversight.md
│   ├── automated-decision-limitations.md
│   ├── error-and-uncertainty.md
│   └── prohibited-data-use.md
└── rights/
    ├── user-control.md
    ├── objection-and-review.md
    └── correction-of-generated-information.md
```

This directory shall accommodate both deterministic software intelligence and optional AI-assisted capabilities.

It shall not imply that every intelligent feature uses an external AI service.

### 47\. Multimodal structure

```text
multimodal/
├── processing/
│   ├── document-processing-notice.md
│   ├── image-processing-notice.md
│   ├── audio-processing-notice.md
│   ├── video-processing-notice.md
│   └── streaming-processing-notice.md
├── extraction/
│   ├── ocr-disclosure.md
│   ├── extraction-accuracy.md
│   ├── human-verification.md
│   └── extracted-data-rights.md
├── migration/
│   ├── legacy-system-import.md
│   ├── physical-record-digitisation.md
│   ├── source-document-preservation.md
│   └── migration-responsibilities.md
└── privacy/
    ├── sensitive-document-processing.md
    ├── third-party-information.md
    ├── source-media-retention.md
    └── processing-location.md
```

The authoritative Multimodal component shall perform extraction and processing.

Legal and Policies shall define applicable permissions, disclosures and responsibilities.

### PART XXIV — LIABILITY AND DISPUTES

### 48\. Liability structure

```text
liability/
├── responsibilities/
│   ├── provider-responsibility.md
│   ├── customer-responsibility.md
│   ├── operator-responsibility.md
│   └── third-party-responsibility.md
├── warranties/
│   ├── contractual-warranties.md
│   ├── statutory-warranties.md
│   └── warranty-limitations.md
├── limitations/
│   ├── liability-limitations.md
│   ├── excluded-losses.md
│   ├── mandatory-exceptions.md
│   └── negotiated-limitations.md
├── indemnification/
│   ├── applicable-indemnities.md
│   ├── claim-notification.md
│   └── claim-cooperation.md
└── extraordinary_events/
    ├── force-majeure.md
    ├── notification-obligations.md
    └── mitigation-responsibilities.md
```

Liability limitations must be reviewed for enforceability in applicable jurisdictions.

They shall not purport to exclude liability that cannot lawfully be excluded.

### 49\. Disputes structure

```text
disputes/
├── complaints/
│   ├── complaint-receipt.md
│   ├── complaint-investigation.md
│   └── complaint-resolution.md
├── resolution/
│   ├── informal-resolution.md
│   ├── negotiation.md
│   ├── mediation.md
│   ├── arbitration.md
│   └── judicial-proceedings.md
├── jurisdiction/
│   ├── governing-law.md
│   ├── competent-forum.md
│   ├── mandatory-consumer-forum.md
│   └── cross-border-disputes.md
├── evidence/
│   ├── contractual-evidence.md
│   ├── acceptance-evidence.md
│   └── relevant-record-preservation.md
└── outcomes/
    ├── settlement.md
    ├── remedies.md
    └── dispute-closure.md
```

No single governing law or dispute-resolution mechanism shall be assumed appropriate for every user worldwide.

### PART XXV — TERMINATION AND EXIT

### 50\. Termination structure

```text
termination/
├── user_initiated/
│   ├── account-closure.md
│   ├── subscription-termination.md
│   └── agreement-termination.md
├── provider_initiated/
│   ├── contractual-breach.md
│   ├── lawful-service-suspension.md
│   ├── termination-notification.md
│   └── termination-review.md
├── organisational/
│   ├── organisation-closure.md
│   ├── member-withdrawal.md
│   ├── administrator-replacement.md
│   └── legal-successorship.md
├── data_exit/
│   ├── data-export.md
│   ├── data-return.md
│   ├── data-deletion.md
│   ├── retained-records.md
│   └── independent-migration.md
└── surviving_obligations/
    ├── confidentiality.md
    ├── record-preservation.md
    ├── accrued-rights.md
    └── dispute-resolution.md
```

The termination of a subscription, licence or account must not automatically imply that all related financial records may lawfully be erased.

The owning application components shall resolve applicable data rights, retention duties and access restrictions.

### PART XXVI — HUMAN RIGHTS, ETHICS AND TRANSPARENCY

### 51\. Human rights structure

```text
human_rights/
├── principles/
│   ├── human-dignity.md
│   ├── non-discrimination.md
│   ├── privacy.md
│   └── freedom-of-association.md
├── access/
│   ├── equitable-access.md
│   ├── accessibility.md
│   └── underserved-communities.md
├── safeguards/
│   ├── unlawful-surveillance.md
│   ├── coercive-access.md
│   └── abusive-data-use.md
└── accountability/
    ├── human-rights-assessment.md
    └── grievance-mechanisms.md
```

### 52\. Ethics structure

```text
ethics/
├── principles/
│   ├── responsible-software.md
│   ├── financial-integrity.md
│   ├── honest-representation.md
│   └── user-autonomy.md
├── commercial/
│   ├── fair-pricing-disclosures.md
│   ├── non-deceptive-design.md
│   └── responsible-commercial-practices.md
├── data/
│   ├── responsible-data-use.md
│   ├── data-exploitation-prevention.md
│   └── confidentiality.md
└── governance/
    ├── ethical-review.md
    ├── conflict-of-interest.md
    └── concern-reporting.md
```

### 53\. Transparency structure

```text
transparency/
├── reports/
│   ├── transparency-report.md
│   ├── data-request-report.md
│   ├── security-disclosure-report.md
│   └── policy-enforcement-report.md
├── requests/
│   ├── government-information-requests.md
│   ├── judicial-orders.md
│   ├── emergency-disclosure-requests.md
│   └── request-assessment.md
├── disclosures/
│   ├── material-policy-changes.md
│   ├── provider-changes.md
│   └── service-limitations.md
└── protection/
    ├── confidential-information.md
    ├── personal-information-redaction.md
    └── lawful-publication-restrictions.md
```

Transparency reports shall preserve user confidentiality and comply with applicable restrictions on disclosure.

### PART XXVII — LEGAL RECORDS AND RETENTION

### 54\. Records structure

```text
records/
├── classification/
│   ├── contractual-records.md
│   ├── acceptance-records.md
│   ├── regulatory-records.md
│   ├── financial-record-boundaries.md
│   └── legal-correspondence.md
├── preservation/
│   ├── record-integrity.md
│   ├── record-authenticity.md
│   ├── record-accessibility.md
│   └── historical-preservation.md
├── evidence/
│   ├── electronic-record-evidence.md
│   ├── electronic-signature-evidence.md
│   ├── document-provenance.md
│   └── chain-of-custody.md
└── disclosure/
    ├── authorised-record-disclosure.md
    ├── record-production.md
    └── confidential-record-protection.md
```

### 55\. Retention structure

```text
retention/
├── schedules/
│   ├── legal-document-retention.md
│   ├── agreement-retention.md
│   ├── acceptance-evidence-retention.md
│   ├── account-data-retention.md
│   ├── telemetry-retention.md
│   └── financial-record-retention-boundary.md
├── legal_holds/
│   ├── legal-hold-authority.md
│   ├── legal-hold-scope.md
│   ├── legal-hold-review.md
│   └── legal-hold-release.md
├── deletion/
│   ├── deletion-eligibility.md
│   ├── deletion-exceptions.md
│   ├── backup-deletion.md
│   ├── cryptographic-erasure.md
│   └── deletion-verification.md
└── reconciliation/
    ├── conflicting-retention-obligations.md
    ├── statutory-preservation.md
    └── retention-expiration.md
```

### 56\. Financial record preservation principle

Vimbai shall distinguish between:

| Operation                     | Legal and architectural meaning                     |
| ----------------------------- | --------------------------------------------------- |
| Account deletion              | Termination or removal of an applicable account     |
| Personal data deletion        | Removal of eligible personal information            |
| Access revocation             | Removal of permission to access information         |
| Subscription cancellation     | Termination of a commercial entitlement             |
| Financial record preservation | Retention of authoritative financial history        |
| Financial correction          | Authoritative correction under financial rules      |
| Legal hold                    | Preservation required by applicable legal authority |
| Backup expiration             | Controlled retirement of eligible recovery copies   |

The existing thirty-day deletion commitment must be reconciled with actual storage, backup, legal hold and retention behaviour.

Legal and Policies shall not implement ledger deletion, database mutation, financial correction or cryptographic erasure.

### PART XXVIII — CONSENT AND CONTRACTUAL ACCEPTANCE

### 57\. Consent structure

```text
consent/
├── classification/
│   ├── privacy-consent.md
│   ├── optional-processing-consent.md
│   ├── marketing-consent.md
│   └── representative-consent.md
├── requirements/
│   ├── informed-consent.md
│   ├── specific-consent.md
│   ├── freely-given-consent.md
│   └── affirmative-consent.md
├── lifecycle/
│   ├── consent-request.md
│   ├── consent-grant.md
│   ├── consent-withdrawal.md
│   └── consent-renewal.md
└── evidence/
    ├── consent-evidence-contract.md
    ├── consent-purpose.md
    └── consent-version.md
```

### 58\. Acceptance structure

```text
acceptance/
├── methods/
│   ├── explicit-acceptance.md
│   ├── electronic-signature.md
│   ├── organisational-acceptance.md
│   └── negotiated-agreement.md
├── applicability/
│   ├── required-acceptance.md
│   ├── acknowledgement-only.md
│   ├── informational-notice.md
│   └── acceptance-exceptions.md
├── lifecycle/
│   ├── initial-acceptance.md
│   ├── amended-agreement.md
│   ├── renewed-acceptance.md
│   └── rejected-agreement.md
├── offline/
│   ├── offline-document-availability.md
│   ├── offline-acceptance-evidence.md
│   ├── delayed-synchronisation.md
│   └── version-reconciliation.md
└── verification/
    ├── incorrect-document-version.md
    ├── unauthorised-signatory.md
    ├── missing-acceptance-evidence.md
    └── disputed-acceptance.md
```

### 59\. Consent and acceptance distinction

| Mechanism                    | Purpose                                                   |
| ---------------------------- | --------------------------------------------------------- |
| Contract acceptance          | Establish applicable contractual agreement                |
| Privacy notice               | Inform users about data processing                        |
| Privacy consent              | Authorise specific processing where consent is applicable |
| Acknowledgement              | Establish receipt or awareness                            |
| Electronic signature         | Establish signing evidence under applicable requirements  |
| Organisational authorisation | Establish authority to represent an organisation          |

Vimbai shall not treat acceptance of the Terms of Service as universal consent to every optional data-processing activity.

### 60\. Legal acceptance evidence model

The legal evidence contract should identify:

```text
LegalAcceptanceEvidence
├── evidence_identity
├── document_identity
├── document_version
├── document_integrity_digest
├── applicable_document_set
├── accepting_party_reference
├── represented_organisation_reference
├── authority_evidence_reference
├── acceptance_method
├── acceptance_scope
├── acceptance_timestamp
├── timestamp_provenance
├── jurisdiction_reference
├── language_reference
├── installation_reference
├── offline_status
├── synchronisation_status
└── verification_status
```

This is a proposed logical evidence specification, not a new Rust data model.

Actual identity resolution, persistence, audit recording, synchronisation and cryptographic verification shall remain with their authoritative components.

### PART XXIX — PUBLICATION AND NOTIFICATION

### 61\. Publication structure

```text
publication/
├── preparation/
│   ├── document-preparation.md
│   ├── applicability-assessment.md
│   ├── technical-claim-verification.md
│   └── legal-review.md
├── approval/
│   ├── publication-authority.md
│   ├── approval-evidence.md
│   └── publication-readiness.md
├── distribution/
│   ├── website-publication.md
│   ├── application-publication.md
│   ├── offline-document-bundle.md
│   └── operator-distribution.md
├── integrity/
│   ├── document-digest.md
│   ├── publication-signature.md
│   └── publication-manifest.md
└── withdrawal/
    ├── superseded-document.md
    ├── erroneous-publication.md
    └── withdrawal-notification.md
```

### 62\. Legal document lifecycle

* Draft

    Prepare the document and establish its ownership and scope.

* Technical verification

    Reconcile every technical and operational claim with implementation evidence.

* Legal review

    Verify applicable law, enforceability and mandatory rights.

* Approval

    Obtain authorisation from the appropriate legal authority.

* Publication

    Publish the approved document with immutable version identity.

* Notification

    Inform affected parties where required.

* Effective operation

    Apply the document according to its effective date and acceptance requirements.

* Supersession

    Introduce an approved replacement without destroying historical evidence.

* Archival

    Preserve previously applicable versions and their provenance.

Publication and legal effectiveness shall be treated as separate events.

A document may be published before its effective date.

### 63\. Notification structure

```text
notification/
├── categories/
│   ├── contractual-change.md
│   ├── privacy-change.md
│   ├── pricing-change.md
│   ├── service-change.md
│   └── regulatory-notification.md
├── requirements/
│   ├── affected-parties.md
│   ├── notification-period.md
│   ├── notification-content.md
│   └── notification-language.md
├── delivery/
│   ├── application-notice.md
│   ├── electronic-mail-notice.md
│   ├── organisational-notice.md
│   └── offline-notice.md
└── evidence/
    ├── notification-dispatch.md
    ├── notification-receipt.md
    └── failed-notification.md
```

The Notifications component shall remain responsible for actual notification delivery.

Legal and Policies shall define when notification is required and what information it must contain.

### PART XXX — LOCALISATION AND MULTILINGUAL LEGAL DOCUMENTS

### 64\. Localisation structure

```text
localisation/
├── languages/
│   ├── language-register.md
│   ├── authoritative-language.md
│   └── supported-language-policy.md
├── translations/
│   ├── source-document-binding.md
│   ├── translation-requirements.md
│   ├── legal-terminology.md
│   └── translation-review.md
├── regional_variants/
│   ├── jurisdictional-variation.md
│   ├── regional-terminology.md
│   └── regional-disclosures.md
├── accessibility/
│   ├── plain-language-version.md
│   ├── accessible-document-version.md
│   └── alternative-document-format.md
└── verification/
    ├── translation-completeness.md
    ├── translation-version-consistency.md
    ├── legal-meaning-preservation.md
    └── conflicting-translation.md
```

Adding another language shall not require rewriting the source legal document.

Every translation shall identify its authoritative source version.

A translated legal document must not silently introduce different contractual obligations unless it is an explicitly approved jurisdictional variant.

### PART XXXI — VERSIONING AND ARCHIVAL

### 65\. Versions structure

```text
versions/
├── identity/
│   ├── document-identity.md
│   ├── version-identity.md
│   ├── content-digest.md
│   └── document-lineage.md
├── lifecycle/
│   ├── draft-version.md
│   ├── approved-version.md
│   ├── published-version.md
│   ├── effective-version.md
│   └── superseded-version.md
├── changes/
│   ├── material-change.md
│   ├── editorial-change.md
│   ├── change-summary.md
│   └── change-impact-assessment.md
└── resolution/
    ├── applicable-historical-version.md
    ├── current-effective-version.md
    ├── future-effective-version.md
    └── conflicting-version.md
```

### 66\. Archives structure

```text
archives/
├── agreements/
├── terms/
├── privacy/
├── security/
├── licensing/
├── service_levels/
├── jurisdictional_addenda/
├── book_addenda/
├── publication_manifests/
└── governance/
    ├── archive-integrity.md
    ├── archive-access.md
    ├── archive-retention.md
    └── archive-verification.md
```

The archive shall preserve exact previously published document content.

An archive may use immutable repository revisions and verified publication artifacts rather than maintaining unnecessary duplicate copies of every historical document.

### 67\. Versioning invariants

A published document shall not be silently edited in place.

Any substantive amendment shall produce a new version, with its own content digest, approval evidence and effective date.

Historical acceptance evidence must continue referencing the exact version originally accepted.

### PART XXXII — EXCEPTIONS, INCIDENTS AND CONTINUITY

### 68\. Exceptions structure

```text
exceptions/
├── contractual/
│   ├── negotiated-exception.md
│   ├── enterprise-addendum.md
│   └── exception-precedence.md
├── regulatory/
│   ├── statutory-exception.md
│   ├── regulatory-exemption.md
│   └── exemption-applicability.md
├── operational/
│   ├── temporary-exception.md
│   ├── emergency-exception.md
│   └── exception-limitations.md
└── governance/
    ├── exception-approval.md
    ├── exception-expiration.md
    ├── exception-register.md
    └── exception-review.md
```

An exception shall identify its scope, authority, justification, duration and applicable restrictions.

No exception may override mandatory law merely because an internal administrator approves it.

### 69\. Incidents structure

```text
incidents/
├── classification/
│   ├── privacy-incident.md
│   ├── security-incident.md
│   ├── contractual-incident.md
│   └── regulatory-incident.md
├── assessment/
│   ├── legal-impact.md
│   ├── affected-parties.md
│   ├── notification-obligations.md
│   └── preservation-obligations.md
├── response/
│   ├── legal-response.md
│   ├── regulator-communication.md
│   ├── customer-communication.md
│   └── contractual-remedies.md
└── review/
    ├── incident-documentation.md
    ├── legal-review.md
    └── corrective-obligations.md
```

### 70\. Continuity structure

```text
continuity/
├── operation/
│   ├── offline-legal-continuity.md
│   ├── independent-operation.md
│   └── service-interruption-obligations.md
├── organisational_changes/
│   ├── provider-restructuring.md
│   ├── contracting-entity-change.md
│   ├── legal-successorship.md
│   └── ownership-change-notification.md
├── service_discontinuation/
│   ├── discontinuation-notification.md
│   ├── data-export-rights.md
│   ├── migration-assistance.md
│   └── surviving-licence-rights.md
└── preservation/
    ├── agreement-continuity.md
    ├── legal-record-continuity.md
    └── independent-document-access.md
```

Users shall not lose access to applicable historical legal documents merely because a hosted service becomes unavailable.

### PART XXXIII — LEGAL DOCUMENT SPECIFICATIONS

### 71\. Specifications structure

```text
specifications/
├── documents/
│   ├── legal-document.schema.json
│   ├── document-metadata.schema.json
│   ├── document-classification.schema.json
│   └── document-reference.schema.json
├── authority/
│   ├── legal-entity-reference.schema.json
│   ├── approval-evidence.schema.json
│   └── representative-authority.schema.json
├── applicability/
│   ├── legal-applicability.schema.json
│   ├── jurisdiction-addendum.schema.json
│   ├── book-addendum.schema.json
│   └── service-applicability.schema.json
├── obligations/
│   ├── legal-obligation.schema.json
│   ├── obligation-reference.schema.json
│   └── obligation-traceability.schema.json
├── acceptance/
│   ├── acceptance-requirement.schema.json
│   ├── acceptance-evidence.schema.json
│   └── consent-requirement.schema.json
├── publication/
│   ├── publication-manifest.schema.json
│   ├── document-bundle.schema.json
│   └── publication-status.schema.json
├── versions/
│   ├── document-version.schema.json
│   ├── document-lineage.schema.json
│   └── supersession.schema.json
└── assurance/
    ├── legal-review.schema.json
    ├── claim-verification.schema.json
    └── readiness-evidence.schema.json
```

These schemas shall describe legal document metadata and integration contracts.

They shall reference existing authoritative identifiers, timestamp representations and common data types rather than redefine them.

### 72\. Proposed legal document metadata

```yaml
document:
  identity: vimbai.terms.general
  version: "1.0.0"
  classification: binding_agreement
  status: draft

authority:
  contracting_entity_ref: null
  document_owner_ref: null
  approval_evidence_ref: null

applicability:
  jurisdictions: []
  book_types: []
  customer_categories: []
  deployment_models: []
  service_references: []

lifecycle:
  created_at: null
  approved_at: null
  published_at: null
  effective_at: null
  supersedes: null

language:
  source_language: en
  translation_of: null

acceptance:
  requirement: pending_legal_review

integrity:
  digest_algorithm: sha256
  content_digest: null

verification:
  legal_review: pending
  technical_review: pending
  publication_authorisation: pending
```

This is an illustrative draft metadata structure, not an approved legal document or final machine-readable contract.

Empty applicability lists must have explicitly defined semantics. They must not accidentally mean worldwide applicability.

### 73\. Legal document status model

```text
Draft
  │
  ▼
Under Review
  │
  ▼
Approved
  │
  ▼
Published
  │
  ▼
Effective
  │
  ▼
Superseded
  │
  ▼
Archived
```

Rejected and withdrawn states shall also be supported through controlled transitions.

Document status, legal effectiveness and user acceptance are separate properties.

### PART XXXIV — NORMATIVE CONTRACTS

### 74\. Contracts structure

```text
contracts/
├── LEGAL-OWNERSHIP-CONTRACT.md
├── LEGAL-AUTHORITY-CONTRACT.md
├── DOCUMENT-CLASSIFICATION-CONTRACT.md
├── LEGAL-APPLICABILITY-CONTRACT.md
├── LEGAL-PRECEDENCE-CONTRACT.md
├── AGREEMENT-CONTRACT.md
├── TERMS-OF-SERVICE-CONTRACT.md
├── PRIVACY-CONTRACT.md
├── DATA-PROTECTION-CONTRACT.md
├── SECURITY-DISCLOSURE-CONTRACT.md
├── LICENSING-CONTRACT.md
├── INTELLECTUAL-PROPERTY-CONTRACT.md
├── COMPLIANCE-BOUNDARY-CONTRACT.md
├── REGULATORY-CONTRACT.md
├── JURISDICTION-CONTRACT.md
├── CONSUMER-PROTECTION-CONTRACT.md
├── SUBSCRIPTION-TERMS-CONTRACT.md
├── SERVICE-LEVEL-CONTRACT.md
├── ACCEPTABLE-USE-CONTRACT.md
├── ACCESSIBILITY-CONTRACT.md
├── DATA-SOVEREIGNTY-CONTRACT.md
├── SELF-HOSTING-CONTRACT.md
├── FEDERATION-CONTRACT.md
├── BOOK-LEGAL-EXTENSION-CONTRACT.md
├── ORGANISATIONAL-AUTHORITY-CONTRACT.md
├── USER-RIGHTS-CONTRACT.md
├── THIRD-PARTY-CONTRACT.md
├── SUBPROCESSOR-CONTRACT.md
├── INTEGRATION-TERMS-CONTRACT.md
├── DISCLOSURE-CONTRACT.md
├── INTELLIGENCE-DISCLOSURE-CONTRACT.md
├── MULTIMODAL-DISCLOSURE-CONTRACT.md
├── LIABILITY-CONTRACT.md
├── DISPUTE-RESOLUTION-CONTRACT.md
├── TERMINATION-CONTRACT.md
├── HUMAN-RIGHTS-CONTRACT.md
├── ETHICS-CONTRACT.md
├── TRANSPARENCY-CONTRACT.md
├── LEGAL-RECORDS-CONTRACT.md
├── RETENTION-CONTRACT.md
├── LEGAL-HOLD-CONTRACT.md
├── CONSENT-CONTRACT.md
├── ACCEPTANCE-CONTRACT.md
├── OFFLINE-ACCEPTANCE-CONTRACT.md
├── PUBLICATION-CONTRACT.md
├── NOTIFICATION-CONTRACT.md
├── LOCALISATION-CONTRACT.md
├── VERSIONING-CONTRACT.md
├── ARCHIVAL-CONTRACT.md
├── EXCEPTION-CONTRACT.md
├── LEGAL-INCIDENT-CONTRACT.md
├── CONTINUITY-CONTRACT.md
├── LEGAL-EVIDENCE-CONTRACT.md
├── TECHNICAL-CLAIM-VERIFICATION-CONTRACT.md
└── LEGAL-READINESS-CONTRACT.md
```

These normative contracts are engineering and governance specifications.

They are not automatically customer-facing legal agreements.

Each binding engineering requirement shall have one authoritative location.

### PART XXXV — EVIDENCE AND VERIFICATION

### 75\. Evidence structure

```text
evidence/
├── provenance/
│   ├── repository-revision.md
│   ├── document-source.md
│   └── document-integrity.md
├── legal/
│   ├── legal-review-evidence.md
│   ├── jurisdiction-review-evidence.md
│   └── regulatory-source-evidence.md
├── technical/
│   ├── encryption-claim-evidence.md
│   ├── privacy-claim-evidence.md
│   ├── deletion-claim-evidence.md
│   └── availability-claim-evidence.md
├── approval/
│   ├── approval-authority-evidence.md
│   └── publication-approval-evidence.md
├── publication/
│   ├── publication-manifest.md
│   ├── effective-document-inventory.md
│   └── notification-evidence.md
└── readiness/
    ├── findings-register.md
    ├── verification-results.md
    └── readiness-assessment.md
```

Production customer acceptance records, confidential legal correspondence and personal information shall not be committed to the source repository.

The repository shall contain evidence specifications, appropriate non-sensitive assurance evidence and references to authorised protected evidence stores.

### 76\. Verification structure

```text
verification/
├── structural/
│   ├── document-register-completeness.md
│   ├── metadata-validation.md
│   ├── duplicate-document-detection.md
│   └── broken-reference-detection.md
├── legal/
│   ├── contracting-entity-verification.md
│   ├── jurisdiction-applicability.md
│   ├── mandatory-rights-verification.md
│   └── contractual-conflict-verification.md
├── technical/
│   ├── implementation-claim-verification.md
│   ├── security-claim-verification.md
│   ├── privacy-claim-verification.md
│   └── service-level-verification.md
├── lifecycle/
│   ├── version-consistency.md
│   ├── effective-date-verification.md
│   ├── publication-authorisation.md
│   └── historical-document-verification.md
├── acceptance/
│   ├── acceptance-version-verification.md
│   ├── representative-authority-verification.md
│   └── offline-acceptance-verification.md
└── boundaries/
    ├── financial-non-interference.md
    ├── application-non-duplication.md
    └── authoritative-component-verification.md
```

### 77\. Obligation traceability

Every substantive obligation shall be traceable from its legal source to its implementation and verification evidence.

Legal source

Applicable legislation or agreement

Legal obligation

Identified requirement and applicability

Responsible component

Authoritative implementation owner

Implementation

Actual application or infrastructure behaviour

Verification

Tests, assessments and operational evidence

Legal publication

Approved and substantiated commitment

An obligation without implementation evidence shall not be reported as satisfied.

### PART XXXVI — TESTS, FIXTURES AND TEMPLATES

### 78\. Tests structure

```text
tests/
├── documents/
│   ├── missing-document-metadata.md
│   ├── invalid-document-reference.md
│   └── duplicate-document-identity.md
├── applicability/
│   ├── multiple-jurisdictions.md
│   ├── unsupported-jurisdiction.md
│   ├── new-book-category.md
│   └── independent-installation.md
├── lifecycle/
│   ├── unauthorised-publication.md
│   ├── premature-effectiveness.md
│   ├── superseded-document.md
│   └── modified-published-document.md
├── acceptance/
│   ├── incorrect-version.md
│   ├── unauthorised-representative.md
│   ├── offline-acceptance.md
│   └── withdrawn-consent.md
├── privacy/
│   ├── unsupported-privacy-claim.md
│   ├── conflicting-retention-obligations.md
│   └── account-deletion-boundary.md
└── integration/
    ├── application-document-resolution.md
    ├── subscription-terms-resolution.md
    ├── legal-notification.md
    └── historical-acceptance-verification.md
```

These Markdown files shall define test scenarios and acceptance requirements.

Executable verification shall integrate with existing repository tooling, CI/CD and XTASK where appropriate.

### 79\. Fixtures structure

```text
fixtures/
├── documents/
│   ├── valid/
│   ├── invalid/
│   ├── draft/
│   ├── effective/
│   └── superseded/
├── applicability/
│   ├── global/
│   ├── jurisdiction_specific/
│   ├── book_specific/
│   └── deployment_specific/
├── acceptance/
│   ├── valid/
│   ├── invalid/
│   └── offline/
└── conflicts/
    ├── incompatible-terms/
    ├── conflicting-versions/
    └── missing-authority/
```

Fixtures shall contain synthetic information rather than actual customer records.

### 80\. Templates structure

```text
templates/
├── agreements/
│   ├── agreement.template.md
│   ├── data-processing.template.md
│   └── service-level.template.md
├── policies/
│   ├── policy.template.md
│   ├── privacy-policy.template.md
│   └── security-disclosure.template.md
├── addenda/
│   ├── jurisdiction-addendum.template.md
│   ├── book-addendum.template.md
│   └── deployment-addendum.template.md
├── governance/
│   ├── legal-review.template.md
│   ├── approval.template.md
│   └── change-assessment.template.md
└── evidence/
    ├── obligation-evidence.template.md
    ├── claim-verification.template.md
    └── publication-evidence.template.md
```

Templates shall never be published as binding agreements without completing their required review and approval.

### 81\. Examples structure

```text
examples/
├── personal-local-only/
│   └── applicable-documents.md
├── household/
│   └── applicable-documents.md
├── community/
│   └── applicable-documents.md
├── company/
│   └── applicable-documents.md
├── enterprise-hosted/
│   └── applicable-documents.md
├── self-hosted/
│   └── applicable-documents.md
├── federated/
│   └── applicable-documents.md
└── cross-jurisdiction/
    └── applicable-documents.md
```

Examples shall be explicitly non-binding and illustrative.

### PART XXXVII — OPERATIONAL RUNBOOKS

### 82\. Runbooks structure

```text
runbooks/
├── documents/
│   ├── CREATE_LEGAL_DOCUMENT.md
│   ├── REVIEW_LEGAL_DOCUMENT.md
│   ├── APPROVE_LEGAL_DOCUMENT.md
│   └── AMEND_LEGAL_DOCUMENT.md
├── publication/
│   ├── PUBLISH_DOCUMENT.md
│   ├── WITHDRAW_DOCUMENT.md
│   ├── NOTIFY_AFFECTED_USERS.md
│   └── VERIFY_PUBLICATION.md
├── expansion/
│   ├── ADD_JURISDICTION.md
│   ├── ADD_BOOK.md
│   ├── ADD_LANGUAGE.md
│   └── ADD_SERVICE_AGREEMENT.md
├── privacy/
│   ├── HANDLE_DATA_SUBJECT_REQUEST.md
│   ├── ASSESS_DATA_BREACH.md
│   ├── ASSESS_DATA_DELETION.md
│   └── ESTABLISH_LEGAL_HOLD.md
├── incidents/
│   ├── INCORRECT_LEGAL_PUBLICATION.md
│   ├── UNSUBSTANTIATED_SECURITY_CLAIM.md
│   ├── REGULATORY_INFORMATION_REQUEST.md
│   └── CONTRACTUAL_DISPUTE.md
└── continuity/
    ├── CHANGE_CONTRACTING_ENTITY.md
    ├── RETIRE_SERVICE.md
    ├── RESTORE_LEGAL_DOCUMENTS.md
    └── VERIFY_HISTORICAL_ACCEPTANCE.md
```

Runbooks shall identify the responsible authority, prerequisites, evidence requirements and prohibited actions.

### PART XXXVIII — DOCUMENTATION ARCHITECTURE

### 83\. Documentation structure

```text
docs/
├── ARCHITECTURE.md
├── RESPONSIBILITY-BOUNDARIES.md
├── DEPENDENCY-CONTRACT.md
├── LEGAL-DOCUMENT-MODEL.md
├── INVARIANTS.md
├── SECURITY-INTEGRATION.md
├── PRIVACY-MODEL.md
├── TENANCY-INTEGRATION.md
├── OFFLINE-INTEGRATION.md
├── IMPLEMENTATION-PLAN.md
├── MIGRATION.md
├── VERIFICATION.md
├── READINESS.md
├── architecture/
│   ├── LEGAL-AUTHORITY.md
│   ├── DOCUMENT-CLASSIFICATION.md
│   ├── DOCUMENT-APPLICABILITY.md
│   ├── JURISDICTION-EXTENSIBILITY.md
│   ├── BOOK-EXTENSIBILITY.md
│   └── NON-DUPLICATION.md
├── lifecycle/
│   ├── DRAFTING.md
│   ├── REVIEW.md
│   ├── APPROVAL.md
│   ├── PUBLICATION.md
│   ├── ACCEPTANCE.md
│   └── ARCHIVAL.md
├── integration/
│   ├── APPLICATION.md
│   ├── USER-INTERFACE.md
│   ├── COMPLIANCE.md
│   ├── MONETIZATION.md
│   └── AUDIT.md
├── evidence/
│   ├── REPOSITORY-BASELINE.md
│   ├── FINDINGS-REGISTER.md
│   ├── LEGAL-REVIEW-EVIDENCE.md
│   └── READINESS-EVIDENCE.md
└── components/
    └── [Supporting component documentation]
```

### 84\. Per-file documentation standard

Every substantive document shall establish its purpose, classification, ownership, authority, implementation status, applicability, exclusions, dependencies, consumers, legal sources, effective date, version, approval requirements, privacy implications, security implications, verification requirements and acceptance criteria.

Existing equivalent documentation shall be expanded or referenced rather than duplicated.

Customer-facing agreements should not be burdened with internal engineering documentation. Their engineering traceability can be maintained through associated metadata and evidence references.

### PART XXXIX — NORMATIVE INVARIANTS

### 85\. Fundamental legal and policy invariants

| ID      | Binding architectural requirement                                             |
| ------- | ----------------------------------------------------------------------------- |
| LEG-001 | Legal and Policies shall remain a documentation and governance component      |
| LEG-002 | Financial logic shall not be implemented within this component                |
| LEG-003 | Ledger Core shall remain authoritative                                        |
| LEG-004 | Existing legal documents shall be preserved                                   |
| LEG-005 | Every document shall have authoritative ownership                             |
| LEG-006 | Every binding agreement shall identify its contracting authority              |
| LEG-007 | Mandatory law shall not be overridden by internal policy                      |
| LEG-008 | Legal applicability shall be explicitly established                           |
| LEG-009 | Jurisdiction identification shall use authoritative common primitives         |
| LEG-010 | Jurisdiction expansion shall remain modular                                   |
| LEG-011 | Book expansion shall remain modular                                           |
| LEG-012 | Language expansion shall remain modular                                       |
| LEG-013 | Deployment-specific obligations shall be distinguishable                      |
| LEG-014 | Published documents shall have unique version identities                      |
| LEG-015 | Published document content shall be integrity-verifiable                      |
| LEG-016 | Published documents shall not be silently modified                            |
| LEG-017 | Historical legal versions shall remain traceable                              |
| LEG-018 | Effective dates shall be explicitly established                               |
| LEG-019 | Publication shall require applicable approval                                 |
| LEG-020 | Binding agreements shall receive qualified legal review                       |
| LEG-021 | Technical claims shall require implementation evidence                        |
| LEG-022 | Unsupported security guarantees shall be prohibited                           |
| LEG-023 | Unsupported regulatory claims shall be prohibited                             |
| LEG-024 | Unsupported certification claims shall be prohibited                          |
| LEG-025 | Privacy disclosures shall reflect actual processing                           |
| LEG-026 | Data collection purposes shall be disclosed where required                    |
| LEG-027 | Data minimisation shall be respected                                          |
| LEG-028 | Optional processing shall have an applicable legal basis                      |
| LEG-029 | Consent shall be distinguished from contract acceptance                       |
| LEG-030 | Consent withdrawal shall be supported where applicable                        |
| LEG-031 | Acceptance shall identify the applicable document version                     |
| LEG-032 | Organisational acceptance shall require applicable authority                  |
| LEG-033 | Acceptance evidence shall remain independently verifiable                     |
| LEG-034 | Offline legal document availability shall be supported                        |
| LEG-035 | Offline acceptance shall preserve provenance                                  |
| LEG-036 | Uncertain offline acceptance shall not be treated as verified                 |
| LEG-037 | Data rights shall be distinguished from software ownership                    |
| LEG-038 | User data shall not automatically become provider property                    |
| LEG-039 | Financial records shall not be deleted through legal document changes         |
| LEG-040 | Account deletion shall respect applicable preservation obligations            |
| LEG-041 | Retention requirements shall be configurable through authoritative mechanisms |
| LEG-042 | Legal holds shall have explicit authority and scope                           |
| LEG-043 | Legal holds shall not authorise financial record mutation                     |
| LEG-044 | Contractual termination shall preserve surviving obligations                  |
| LEG-045 | Subscription cancellation shall not automatically destroy financial history   |
| LEG-046 | Monetization shall remain authoritative for entitlements                      |
| LEG-047 | Published commercial terms shall reference approved pricing                   |
| LEG-048 | Mandatory consumer rights shall be preserved                                  |
| LEG-049 | Refund obligations shall reflect applicable law                               |
| LEG-050 | Service-level commitments shall have measurable definitions                   |
| LEG-051 | Monitoring shall remain authoritative for operational measurements            |
| LEG-052 | Hosted and self-hosted responsibilities shall be distinguishable              |
| LEG-053 | Independent operators shall retain applicable administrative independence     |
| LEG-054 | Federation shall not imply unrestricted information exchange                  |
| LEG-055 | Cross-border processing shall require applicable safeguards                   |
| LEG-056 | Actual subprocessors shall be identifiable                                    |
| LEG-057 | Third-party examples shall not be presented as verified providers             |
| LEG-058 | Intellectual property obligations shall respect applicable licences           |
| LEG-059 | Whitepapers shall be distinguished from binding agreements                    |
| LEG-060 | Translations shall identify their authoritative source                        |
| LEG-061 | Material changes shall receive applicable notification                        |
| LEG-062 | Legal exceptions shall have defined authority and scope                       |
| LEG-063 | Exceptions shall not override mandatory law                                   |
| LEG-064 | Legal incidents shall preserve applicable evidence                            |
| LEG-065 | Confidential legal records shall remain protected                             |
| LEG-066 | Production personal information shall not be committed to the repository      |
| LEG-067 | Legal publication shall support accessible formats                            |
| LEG-068 | Automated analysis disclosures shall reflect actual behaviour                 |
| LEG-069 | Multimodal processing disclosures shall reflect actual data flows             |
| LEG-070 | Legal disclaimers shall not replace engineering correctness                   |
| LEG-071 | Compliance evaluation shall remain application-owned                          |
| LEG-072 | Security enforcement shall remain application-owned                           |
| LEG-073 | Identity and authorisation shall remain application-owned                     |
| LEG-074 | Persistence shall remain adapter-owned                                        |
| LEG-075 | Audit evidence shall remain with authoritative evidence components            |
| LEG-076 | Notification delivery shall remain platform-owned                             |
| LEG-077 | Legal requirements shall be traceable to implementation owners                |
| LEG-078 | Missing evidence shall not be treated as successful verification              |
| LEG-079 | Legal publication readiness shall require actual approval evidence            |
| LEG-080 | Legal restructuring shall preserve authoritative financial guarantees         |

### PART XL — EXISTING FILE MIGRATION

### 86\. Required reconciliation of existing documents

| Existing document             | Proposed canonical destination                          |
| ----------------------------- | ------------------------------------------------------- |
| Data_Processing_Agreement.md  | agreements/data_processing/Data_Processing_Agreement.md |
| End_User_License_Agreement.md | licensing/end_user/End_User_License_Agreement.md        |
| Privacy_Policy.md             | privacy/Privacy_Policy.md                               |
| Security_Whitepaper.md        | security/whitepapers/Security_Whitepaper.md             |
| Service_Level_Agreement.md    | service_levels/agreements/Service_Level_Agreement.md    |
| Terms_of_Service.md           | terms/Terms_of_Service.md                               |

### 87\. Migration requirements

The restructuring shall follow a controlled sequence.

* Inventory — Identify all existing legal documents and their consumers.

* Preserve — Record existing content identities and publication history.

* Classify — Establish canonical ownership and destination.

* Move — Relocate existing files without silently changing their content.

* Reconcile — Update application, website, documentation and release references.

* Expand — Address substantive legal and technical deficiencies.

* Review — Obtain applicable legal and technical approval.

* Publish — Introduce approved versions with appropriate notifications.

* Verify — Confirm historical accessibility and reference integrity.

Existing public document URLs should remain accessible through appropriate redirects or compatibility references where required.

A structural file relocation shall not be treated as a new contractual agreement unless its substantive legal content changes.

### PART XLI — IMPLEMENTATION ROADMAP

### 88\. Dependency-first implementation sequence

| Phase | Required work                                     |
| ----- | ------------------------------------------------- |
| 1     | Complete repository-wide legal document discovery |
| 2     | Reconcile applicable AGENTS and ADRs              |
| 3     | Identify authoritative software licences          |
| 4     | Identify the contracting legal entity             |
| 5     | Establish legal document ownership                |
| 6     | Establish responsibility boundaries               |
| 7     | Identify existing document consumers              |
| 8     | Preserve existing document identities             |
| 9     | Establish canonical directory structure           |
| 10    | Establish document classification                 |
| 11    | Establish legal document register                 |
| 12    | Establish metadata specifications                 |
| 13    | Establish document versioning                     |
| 14    | Establish legal applicability model               |
| 15    | Establish legal precedence rules                  |
| 16    | Expand Terms of Service                           |
| 17    | Expand EULA                                       |
| 18    | Expand Data Processing Agreement                  |
| 19    | Expand Privacy Policy                             |
| 20    | Verify Security Whitepaper claims                 |
| 21    | Reconcile Service Level Agreement                 |
| 22    | Establish subprocessor register                   |
| 23    | Establish data-processing inventory               |
| 24    | Verify encryption disclosures                     |
| 25    | Verify key custody disclosures                    |
| 26    | Verify data deletion commitments                  |
| 27    | Establish retention requirements                  |
| 28    | Establish legal hold requirements                 |
| 29    | Establish consumer protection provisions          |
| 30    | Establish subscription terms                      |
| 31    | Reconcile Book-specific commercial requirements   |
| 32    | Establish Personal Book addenda                   |
| 33    | Establish Household Book addenda                  |
| 34    | Establish Community Book addenda                  |
| 35    | Establish Sole Trader Book addenda                |
| 36    | Establish Company Book addenda                    |
| 37    | Establish Book extension contracts                |
| 38    | Establish jurisdiction extension contracts        |
| 39    | Conduct initial Zimbabwe legal review             |
| 40    | Establish international applicability framework   |
| 41    | Establish self-hosting agreements                 |
| 42    | Establish federation agreements                   |
| 43    | Establish data sovereignty provisions             |
| 44    | Establish enterprise agreements                   |
| 45    | Establish organisational authority requirements   |
| 46    | Establish acceptable-use policy                   |
| 47    | Establish accessibility policy                    |
| 48    | Establish liability provisions                    |
| 49    | Establish dispute-resolution provisions           |
| 50    | Establish termination and exit provisions         |
| 51    | Establish intelligence disclosures                |
| 52    | Establish multimodal disclosures                  |
| 53    | Establish consent requirements                    |
| 54    | Establish acceptance evidence contracts           |
| 55    | Establish offline acceptance contracts            |
| 56    | Establish publication lifecycle                   |
| 57    | Establish notification requirements               |
| 58    | Establish multilingual document governance        |
| 59    | Establish archival architecture                   |
| 60    | Establish legal exception governance              |
| 61    | Establish legal incident procedures               |
| 62    | Establish continuity requirements                 |
| 63    | Reconcile application integration contracts       |
| 64    | Reconcile website and UI consumers                |
| 65    | Establish automated structural verification       |
| 66    | Establish technical claim verification            |
| 67    | Complete operational runbooks                     |
| 68    | Complete substantive per-file documentation       |
| 69    | Conduct independent D4 design review              |
| 70    | Obtain applicable legal publication approval      |

### PART XLII — D4 DESIGN READINESS

### 89\. Design readiness review

Legal and Policies D4 review

### 0/29

### 0%

Complete repository discovery

Applicable AGENTS and ADRs reconciled

Contracting legal entity established

Legal ownership established

Canonical document register

Existing documents reconciled

Software licence reconciliation

Legal applicability contracts

Jurisdiction extension contracts

Book extension contracts

Privacy and processing contracts

Technical security claims verified

Data retention contracts

Consumer protection contracts

Subscription terms reconciliation

Service-level contracts

Self-hosting contracts

Federation contracts

Data sovereignty contracts

Consent and acceptance contracts

Offline legal operation

Versioning and archival contracts

Publication and notification contracts

Multilingual document governance

Application integration contracts

Automated verification contracts

Per-file documentation

Independent legal review

Independent D4 design approval

Copy review checklistManual assessment checklist. Completion does not independently establish legal enforceability or D4 certification.

### 90\. Production acceptance scenarios

| Scenario                                | Required outcome                                       |
| --------------------------------------- | ------------------------------------------------------ |
| New Book introduced                     | Only necessary legal addenda added                     |
| New jurisdiction introduced             | Existing global foundation preserved                   |
| New language introduced                 | Source document remains authoritative                  |
| User operates entirely offline          | Applicable legal documents remain available            |
| Agreement amended                       | New version created                                    |
| Historical agreement requested          | Exact historical version retrievable                   |
| Unapproved document published           | Publication verification fails                         |
| Contracting entity missing              | Binding publication blocked                            |
| Unsupported encryption claim            | Claim rejected or appropriately qualified              |
| Subprocessor changes                    | Applicable review and notification performed           |
| User withdraws optional consent         | Applicable processing restrictions enforced            |
| Organisation accepts agreement          | Representative authority established                   |
| Account deletion requested              | Applicable retention and deletion obligations resolved |
| Financial record subject to legal hold  | Authoritative record preserved                         |
| Subscription expires                    | Applicable exit and access rights preserved            |
| Independent installation deployed       | Operator responsibilities established                  |
| Federation established                  | Applicable exchange responsibilities identified        |
| Hosted service unavailable              | SLA assessed against defined measurement               |
| Consumer has mandatory statutory rights | Contractual terms do not unlawfully override them      |
| Legal document integrity compromised    | Verification fails                                     |
| Translation changes legal meaning       | Publication blocked pending review                     |
| Technical implementation changes        | Affected legal claims reassessed                       |
| Regulatory requirement changes          | Applicable obligations reviewed                        |
| Historical acceptance disputed          | Authoritative evidence remains available               |
| Infrastructure unavailable              | Applicable offline legal continuity preserved          |
| Legal policy changes                    | Ledger integrity remains unaffected                    |

### PART XLIII — EXPECTED CAPABILITIES

### 91\. What the expanded architecture will enable

Global legal extensibility

Support additional jurisdictions without rewriting the legal foundation.

Privacy-first governance

Maintain explicit, verifiable data-processing commitments.

Book-specific agreements

Introduce new Books through modular legal addenda.

Sovereign operation

Define independent hosting and operator responsibilities.

Historical accountability

Preserve exact previously applicable agreements.

Multilingual operation

Maintain controlled translations and local variations.

Offline legal continuity

Keep applicable agreements available without connectivity.

Contractual clarity

Distinguish rights, obligations and responsible parties.

Independent assurance

Trace legal commitments to implementation evidence.

Federated governance

Support independent legal and administrative authorities.

Financial preservation

Respect legal retention without duplicating ledger logic.

Institutional adoption

Support enterprise, government and organisational agreements.

### PART XLIV — REPOSITORY EVIDENCE AND COMPLETION STATUS

### 92\. Repository sources inspected

The legal directory inspection was pinned to:

```text
Repository:
Benwellonedge28/Vimbai

Commit:
23463f55e918025d2b61e64a424156f28836d801
```

| Repository resource                | Inspection status                             |
| ---------------------------------- | --------------------------------------------- |
| Legal and Policies directory       | Complete recursive inventory                  |
| Data Processing Agreement          | Completely read                               |
| End User License Agreement         | Completely read                               |
| Privacy Policy                     | Completely read                               |
| Security Whitepaper                | Completely read                               |
| Service Level Agreement            | Completely read                               |
| Terms of Service                   | Completely read                               |
| Repository-wide document consumers | Search initiated; incomplete                  |
| Repository-wide governance         | Not fully audited in this turn                |
| Authoritative software licences    | Require reconciliation                        |
| Technical implementation claims    | Require source-level verification             |
| Applicable legislation             | Requires jurisdiction-specific legal research |

### 93\. Completion status

Existing documents inspected

### 6/6

Identified findings

### 28

Normative invariants

### 80

Proposed normative contracts

### 55

Implementation phases

### 70

D4 review gates

### 29

D4 certification

Pending

### 94\. Outstanding work and limitations

All six existing legal documents were read completely before establishing the expanded design.

However, the complete repository-wide governance documents, software licences, ADRs, application consumers, website consumers, encryption implementation, data deletion mechanisms, backup retention behaviour, commercial configuration and monitoring evidence have not been fully audited in this turn.

The proposed directories, contracts, schemas and supporting documents are target architectural specifications. They do not represent existing implemented files.

No repository files have been modified. No binding legal agreements have been approved, no jurisdiction-specific legal compliance has been certified, and no executable verification tests have been performed.

The contracting legal entity, liability limitations, governing law, statutory obligations and jurisdiction-specific contractual provisions require appropriate legal review before publication.

The proposed hierarchy should be populated with substantive documents progressively, not with empty directories or placeholder agreements.

### PART XLV — FINAL ARCHITECTURAL PRINCIPLE

### 95\. Vimbai legal and financial separation

| Component           | Fundamental responsibility                                       |
| ------------------- | ---------------------------------------------------------------- |
| Ledger Core         | Authoritative financial recording integrity                      |
| Accounting          | Financial recognition and treatment                              |
| Common Jurisdiction | Jurisdictional computational primitives                          |
| Common Contracts    | Computational contract primitives                                |
| Compliance          | Executable compliance assessment                                 |
| Security            | Application protection                                           |
| Identity            | Authentication and identity                                      |
| Monetization        | Commercial entitlement enforcement                               |
| Audit               | Independently verifiable operational evidence                    |
| Documents           | Document lifecycle mechanisms                                    |
| Infrastructure      | Operational deployment and protection                            |
| Legal and Policies  | Legal obligations, agreements, disclosures and policy governance |

The `legal-and-policies/` directory shall become Vimbai's comprehensive, modular, globally extensible, privacy-first and sovereign legal governance foundation.

It shall support independent installations, individuals, households, communities, businesses, governments and international organisations without requiring a fundamental legal restructuring whenever Vimbai introduces another Book, jurisdiction, language, deployment model or financial capability.

Most importantly, legal obligations shall remain traceable, technical commitments shall remain verifiable, historical agreements shall remain preserved, and no legal or policy mechanism shall weaken Vimbai's authoritative financial guarantees.
