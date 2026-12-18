# Domain Identity, first design-doc batch

Repository pin: `ddae2b599eecf9032955ce2d6fa2698e358ccd1d`.
Authority: live pinned `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md`
(blob `ee149516b3091354a6e1e7cd445423fc10194231`), §§55–61. The complete pinned directory walk shows exactly five files: Cargo manifest, both designs, and `src/lib.rs`/`src/kyc.rs`; no docs tree exists at this pin. The original and expanded master files remain unchanged. Listed below are literal Markdown leaf paths relative to this crate, not directories, Cargo, inferred leaves or a claim that the master’s ellipsis is resolved. §57 describes §56 paths and §61 defines contract format; neither names additional leaves.

| Master heading | Literal path | Status |
|---|---|---|
| §55 | `AGENTS.md` | Not present; deferred |
| §55 | `README.md` | Not present; deferred |
| §55 | `IDENTITY-DESIGN.md` | Present; preserve |
| §55 | `IDENTITY-CONTRACT.md` | Not present; deferred |
| §55 | `CHANGELOG.md` | Not present; deferred |
| §56 | `docs/RESPONSIBILITY_BOUNDARIES.md` | Drafted here |
| §56 | `docs/DEPENDENCY_CONTRACT.md` | Not present; deferred |
| §56 | `docs/DATA_MODEL.md` | Not present; deferred |
| §56 | `docs/INVARIANTS.md` | Not present; deferred |
| §56 | `docs/SECURITY_INTEGRATION.md` | Not present; deferred |
| §56 | `docs/PLATFORM_IDENTITY_INTEGRATION.md` | Drafted here |
| §56 | `docs/BOOKS_INTEGRATION.md` | Not present; deferred |
| §56 | `docs/DOCUMENTS_INTEGRATION.md` | Not present; deferred |
| §56 | `docs/ACCESS_CONTROL_INTEGRATION.md` | Not present; deferred |
| §56 | `docs/COMPLIANCE_INTEGRATION.md` | Not present; deferred |
| §56 | `docs/OFFLINE_INTEGRATION.md` | Not present; deferred |
| §56 | `docs/MIGRATION.md` | Drafted here |
| §56 | `docs/VERIFICATION.md` | Drafted here |
| §56 | `docs/IMPLEMENTATION_PLAN.md` | Not present; deferred |
| §56 | `docs/READINESS.md` | Not present; deferred |
| §58 | `docs/architecture/OVERVIEW.md` | Not present; deferred |
| §58 | `docs/architecture/SUBJECT_MODEL.md` | Not present; deferred |
| §58 | `docs/architecture/PROFILE_MODEL.md` | Not present; deferred |
| §58 | `docs/architecture/ATTRIBUTE_MODEL.md` | Not present; deferred |
| §58 | `docs/architecture/IDENTIFIER_MODEL.md` | Not present; deferred |
| §58 | `docs/architecture/EVIDENCE_MODEL.md` | Not present; deferred |
| §58 | `docs/architecture/VERIFICATION_MODEL.md` | Not present; deferred |
| §58 | `docs/architecture/ASSURANCE_MODEL.md` | Not present; deferred |
| §58 | `docs/architecture/AUTHORITY_MODEL.md` | Not present; deferred |
| §58 | `docs/architecture/RELATIONSHIP_MODEL.md` | Not present; deferred |
| §58 | `docs/architecture/ATTESTATION_MODEL.md` | Not present; deferred |
| §58 | `docs/architecture/IDENTITY_EXCHANGE_MODEL.md` | Not present; deferred |
| §58 | `docs/architecture/PRIVACY_MODEL.md` | Not present; deferred |
| §58 | `docs/architecture/CONCURRENCY_MODEL.md` | Not present; deferred |
| §58 | `docs/architecture/LIFECYCLE_MODEL.md` | Not present; deferred |
| §59 | `docs/subsystems/FOUNDATION.md` | Not present; deferred |
| §59 | `docs/subsystems/CONTRACTS.md` | Not present; deferred |
| §59 | `docs/subsystems/SUBJECTS.md` | Not present; deferred |
| §59 | `docs/subsystems/PROFILES.md` | Not present; deferred |
| §59 | `docs/subsystems/ATTRIBUTES.md` | Not present; deferred |
| §59 | `docs/subsystems/IDENTIFIERS.md` | Not present; deferred |
| §59 | `docs/subsystems/EVIDENCE.md` | Not present; deferred |
| §59 | `docs/subsystems/VERIFICATION.md` | Not present; deferred |
| §59 | `docs/subsystems/ASSURANCE.md` | Not present; deferred |
| §59 | `docs/subsystems/CUSTOMER_IDENTITY.md` | Not present; deferred |
| §59 | `docs/subsystems/BUSINESS_IDENTITY.md` | Not present; deferred |
| §59 | `docs/subsystems/COUNTERPARTIES.md` | Not present; deferred |
| §59 | `docs/subsystems/RESOLUTION.md` | Not present; deferred |
| §59 | `docs/subsystems/RELATIONSHIPS.md` | Not present; deferred |
| §59 | `docs/subsystems/IDENTITY_ATTESTATIONS.md` | Not present; deferred |
| §59 | `docs/subsystems/AUTHORITIES.md` | Not present; deferred |
| §59 | `docs/subsystems/IDENTITY_EXCHANGE.md` | Not present; deferred |
| §59 | `docs/subsystems/PRIVACY.md` | Not present; deferred |
| §59 | `docs/subsystems/POLICIES.md` | Not present; deferred |
| §59 | `docs/subsystems/OFFLINE.md` | Not present; deferred |
| §59 | `docs/subsystems/DISPUTES.md` | Not present; deferred |
| §59 | `docs/subsystems/LIFECYCLE.md` | Not present; deferred |
| §59 | `docs/subsystems/INTEGRATION.md` | Not present; deferred |
| §59 | `docs/subsystems/EVENTS.md` | Not present; deferred |
| §59 | `docs/subsystems/QUERIES.md` | Not present; deferred |
| §59 | `docs/subsystems/WORKLOADS.md` | Not present; deferred |
| §59 | `docs/subsystems/IMPORT.md` | Not present; deferred |
| §59 | `docs/subsystems/MIGRATION.md` | Not present; deferred |
| §59 | `docs/subsystems/COMPATIBILITY.md` | Not present; deferred |
| §60 | `docs/components/LIB-CONTRACT.md` | Not present; deferred |
| §60 | `docs/components/KYC-LEGACY-CONTRACT.md` | Drafted here |
| §60 | `docs/components/ERROR-CONTRACT.md` | Not present; deferred |
| §60 | `docs/components/RESULT-CONTRACT.md` | Not present; deferred |
| §60 | `docs/components/foundation/DESIGN.md` | Not present; deferred |
| §60 | `docs/components/foundation/MOD-CONTRACT.md` | Not present; deferred |
| §60 | `docs/components/foundation/SUBJECT-ID-CONTRACT.md` | Not present; deferred |
| §60 | `docs/components/foundation/PROFILE-ID-CONTRACT.md` | Not present; deferred |
| §60 | `docs/components/foundation/EVIDENCE-ID-CONTRACT.md` | Not present; deferred |
| §60 | `docs/components/foundation/INVARIANTS-CONTRACT.md` | Not present; deferred |
| §60 | `docs/components/subjects/DESIGN.md` | Not present; deferred |
| §60 | `docs/components/subjects/SUBJECT-CONTRACT.md` | Not present; deferred |
| §60 | `docs/components/subjects/SUBJECT-TYPE-CONTRACT.md` | Not present; deferred |
| §60 | `docs/components/subjects/natural_person/DESIGN.md` | Not present; deferred |
| §60 | `docs/components/subjects/natural_person/PERSON-CONTRACT.md` | Not present; deferred |
| §60 | `docs/components/subjects/natural_person/CIVIL-IDENTITY-CONTRACT.md` | Not present; deferred |
| §60 | `docs/components/evidence/DESIGN.md` | Not present; deferred |
| §60 | `docs/components/evidence/EVIDENCE-CONTRACT.md` | Not present; deferred |
| §60 | `docs/components/verification/DESIGN.md` | Not present; deferred |
| §60 | `docs/components/verification/VERIFICATION-REQUEST-CONTRACT.md` | Not present; deferred |
| §60 | `docs/components/verification/VERIFICATION-RESULT-CONTRACT.md` | Not present; deferred |

The five targets map to §§56–57 (boundaries, Platform Identity integration, migration, verification) and §60 (KYC legacy companion with §61 applicability). Original and expanded designs, Cargo, src/lib.rs and src/kyc.rs are untouched. Both verified by-subject route aliases, prior scoped subject/identity references, historical assessments, and input precision limits remain review obligations. The compatibility path does not promote prior document-count verification or claim runtime readiness. Runtime tests NotRun; no archive comparison or wholesale replacement.


## Batch 116 reconciliation: approval is distinct from declared dependencies

Both pinned Identity manifests were inspected. Domain Identity declares Common, Store and serde_json; Platform Identity (`vimbai_sso`) uses Common and Store plus external libraries. No direct dependency between the two Identity crates was declared in either manifest. That observation says nothing about transitive closure, resolved features/targets or approval. Require the dependency and continuity gates before publication. No original Identity clause parity is asserted. See [cutover gates](BATCH-116-CUTOVER-GATES.md).

