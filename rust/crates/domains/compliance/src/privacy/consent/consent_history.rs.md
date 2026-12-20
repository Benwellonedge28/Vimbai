<!-- Qualify consent history in compliance privacy / consent; planned design only, no implementation claimed. -->

# Ownership

This file owns consent history evidence, qualification and historical references in privacy / consent.

# Does not own

This file does not own external determinations, mutation of source-owner records, cash movement, operational action, access granting or Ledger posting.

# Invariants

Administrative evidence only: compare observed records and prove their scope; do not execute the referenced workflow. The source companion specifies: Separate request received, identity/authority verified, approved processing and complete owner execution. Consent withdrawn persists as history; retention hold and audience checks independently gate disposition. Avoid exposing subject existence or data. No external notices or deletion in fixtures. Qualify consent history under current purpose, scope and independent authority; minimize sensitive visible data and never infer consent or fulfillment from a cached status. Keep this privacy / consent outcome distinct from downstream owner commitments.

# Integration

~~~text
Qualified privacy / consent input for consent history
   ↓
Qualify consent history in compliance privacy / consent
   ↓
Authorized compliance privacy / consent reviewer
~~~

# Scalability

Page consent history by stable authorized scope and recorded revision; expose incomplete results without implied qualification.

# Determinism

Compare the exact consent history evidence edition and original source reference at the pinned scope; keep earlier cuts reproducible.

# Resource safety

Use safe Rust contracts and minimal scoped references; do not disclose protected source detail or proceed with unavailable authority.

# Errors

UnavailableEvidence or ScopeConflict leaves prior consent history unchanged; NotRun remains distinct from a qualified or observed outcome.

# Serialization

Version `RequestId`, `SubjectRef`, `Scope`, `Purpose`, `GrantRef`, `HoldRef`, `OwnerReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Exercise Rev176 N against the named consent history evidence kind: A deletion request is recorded while a hold applies. Keep RequestPending/Held, not deleted; revocation stops further disclosure yet retains qualified original consent history.
