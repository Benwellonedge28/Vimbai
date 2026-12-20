<!-- Qualify verification input in audit verification / independent; planned design only, no implementation claimed. -->

# Ownership

This file owns verification input evidence, qualification and historical references in verification / independent.

# Does not own

This file does not own external determinations, mutation of source-owner records, cash movement, operational action, access granting or Ledger posting.

# Invariants

Administrative evidence only: compare observed records and prove their scope; do not execute the referenced workflow. The source companion specifies: Use established verified providers only. Keep check results for bytes, current authority, history coverage and original source evidence independent. Unavailable checkpoints yield NotVerified, not a claim about protections or underlying algorithms. Verification input retains qualified owner, subject, edition, origin, applicable coverage and review result. Evidence known to exist is not automatically sufficient or disclosable. Keep this verification / independent outcome distinct from downstream owner commitments.

# Integration

~~~text
Qualified verification / independent input for verification input
   ↓
Qualify verification input in audit verification / independent
   ↓
Authorized audit verification / independent reviewer
~~~

# Scalability

Page verification input by stable authorized scope and recorded revision; expose incomplete results without implied qualification.

# Determinism

Compare the exact verification input evidence edition and original source reference at the pinned scope; keep earlier cuts reproducible.

# Resource safety

Use safe Rust contracts and minimal scoped references; do not disclose protected source detail or proceed with unavailable authority.

# Errors

UnavailableEvidence or ScopeConflict leaves prior verification input unchanged; NotRun remains distinct from a qualified or observed outcome.

# Serialization

Version `EnvelopeEdition`, `Scope`, `SubjectRef`, `Revision`, `CoverageRange`, `CheckpointRef`, `VerifierOutcome`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** Exercise Rev176 J against the named verification input evidence kind: Use a synthetic timeline of 12 required entries with only 11 present. Eleven valid integrity results still produce incomplete verification. A complete snapshot from a different scope never satisfies the original request.
