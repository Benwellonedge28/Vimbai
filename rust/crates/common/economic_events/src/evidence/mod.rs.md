## As built, 2026-12-30

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: the first user, a sale recorded as events before it is posted, needs none of it.

<!-- Src Evidence module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named evidence module interfaces, including `actuarial_evidence.rs`, `attestation_reference.rs`, `contract_reference.rs`, `document_reference.rs`, `evidence_reference.rs`, `evidence_relationship.rs`, `evidence_type.rs`, `evidence_validation.rs`, `measurement_evidence.rs`, `observation_reference.rs`, `valuation_evidence.rs`, `verification_reference.rs`. The pinned owner design declares `src/evidence/mod.rs` at line 890.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `actuarial_evidence`, `attestation_reference`, `contract_reference`, `document_reference`, `evidence_reference`, `evidence_relationship`, `evidence_type`, `evidence_validation`, `measurement_evidence`, `observation_reference`, `valuation_evidence`, `verification_reference`. Resolve individual prerequisite evidence before qualified interpretation. Every effect must preserve authoritative scope and source edition. Observation, acceptance, financial recognition, settlement and durable posting are distinct. Expose each previously verified child interface only in its declared role: `actuarial_evidence.rs`, `attestation_reference.rs`, `contract_reference.rs`, `document_reference.rs`, `evidence_reference.rs`, `evidence_relationship.rs`, `evidence_type.rs`, `evidence_validation.rs`, `measurement_evidence.rs`, `observation_reference.rs`, `valuation_evidence.rs`, `verification_reference.rs`. Importing the group dispatches no work.

# Integration

~~~text
Designated evidence and verification owners
   ↓
Src Evidence module boundary
   ↓
Economic fact qualification
~~~

# Scalability

No semantic limit is imposed on valid evidence records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin event/schema edition, scope and temporal basis. Order by qualified source edition, evidence identity and permitted purpose. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Retain scoped opaque references and approved projections. Do not expose private values via diagnostics or lookup errors.

# Errors

Use typed DisclosureDenied / EvidenceUnavailable / IntegrityMismatch / OwnerMismatch outcomes. Keep committed state and earlier qualified evidence unchanged when admission fails.

# Serialization

Version boundary fields `evidence_ref`, `issuer_ref`, `scope`, `source_revision`, `qualification`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Integrity, privacy and authority (NotRun). Prepare independently intact evidence for another Book with same amounts and original-looking ID. Qualified validation refuses scope despite matching bytes/metadata. A restricted beneficiary reference remains opaque in authorized minimum-data projection and absent where not authorized. Correcting a source preserves original independently authorized evidence and disclosure cutoffs. In a synthetic composition fixture, import each previously qualified child (`actuarial_evidence.rs`, `attestation_reference.rs`, `contract_reference.rs`, `document_reference.rs`, `evidence_reference.rs`, `evidence_relationship.rs`, `evidence_type.rs`, `evidence_validation.rs`, `measurement_evidence.rs`, `observation_reference.rs`, `valuation_evidence.rs`, `verification_reference.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
