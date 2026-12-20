<!-- Qualify auditee reference in audit engagement / participants; planned design only, no implementation claimed. -->

# Ownership

This file owns auditee reference evidence, qualification and historical references in engagement / participants.

# Does not own

This file does not own external determinations, mutation of source-owner records, cash movement, operational action, access granting or Ledger posting.

# Invariants

Administrative evidence only: compare observed records and prove their scope; do not execute the referenced workflow. The source companion specifies: Pin engagement scope, objective, methods and authority before work starts. A caller-provided status or date cannot substitute for a qualified transition or authoritative recording time; changes preserve prior scope and outputs. Auditee reference retains qualified owner, subject, edition, origin, applicable coverage and review result. Evidence known to exist is not automatically sufficient or disclosable. Keep this engagement / participants outcome distinct from downstream owner commitments.

# Integration

~~~text
Qualified engagement / participants input for auditee reference
   ↓
Qualify auditee reference in audit engagement / participants
   ↓
Authorized audit engagement / participants reviewer
~~~

# Scalability

Page auditee reference by stable authorized scope and recorded revision; expose incomplete results without implied qualification.

# Determinism

Compare the exact auditee reference evidence edition and original source reference at the pinned scope; keep earlier cuts reproducible.

# Resource safety

Use safe Rust contracts and minimal scoped references; do not disclose protected source detail or proceed with unavailable authority.

# Errors

UnavailableEvidence or ScopeConflict leaves prior auditee reference unchanged; NotRun remains distinct from a qualified or observed outcome.

# Serialization

Version `EngagementId`, `BookScope`, `Revision`, `CriteriaRef`, `EffectivePeriod`, `ApprovalRef`, `Status`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** Exercise Rev176 A against the named auditee reference evidence kind: An engagement under scope E1 accepts no work from E2 even when the same display name exists. Closing with missing required review returns TransitionDenied; a separately approved scope revision retains E1 history.
