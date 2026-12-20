<!-- Qualify breach assessment in compliance privacy / breaches; planned design only, no implementation claimed. -->

# Ownership

This file owns breach assessment evidence, qualification and historical references in privacy / breaches.

# Does not own

This file does not own external determinations, mutation of source-owner records, cash movement, operational action, access granting or Ledger posting.

# Invariants

Administrative evidence only: compare observed records and prove their scope; do not execute the referenced workflow. The source companion specifies: Separate request received, identity/authority verified, approved processing and complete owner execution. Consent withdrawn persists as history; retention hold and audience checks independently gate disposition. Avoid exposing subject existence or data. No external notices or deletion in fixtures. For breach assessment, require qualified source, scope, method, cutoff and completeness. Evidence presence alone and an empty sample cannot qualify a passed control. Keep this privacy / breaches outcome distinct from downstream owner commitments.

# Integration

~~~text
Qualified privacy / breaches input for breach assessment
   ↓
Qualify breach assessment in compliance privacy / breaches
   ↓
Authorized compliance privacy / breaches reviewer
~~~

# Scalability

Page breach assessment by stable authorized scope and recorded revision; expose incomplete results without implied qualification.

# Determinism

Compare the exact breach assessment evidence edition and original source reference at the pinned scope; keep earlier cuts reproducible.

# Resource safety

Use safe Rust contracts and minimal scoped references; do not disclose protected source detail or proceed with unavailable authority.

# Errors

UnavailableEvidence or ScopeConflict leaves prior breach assessment unchanged; NotRun remains distinct from a qualified or observed outcome.

# Serialization

Version `RequestId`, `SubjectRef`, `Scope`, `Purpose`, `GrantRef`, `HoldRef`, `OwnerReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Exercise Rev176 N against the named breach assessment evidence kind: A deletion request is recorded while a hold applies. Keep RequestPending/Held, not deleted; revocation stops further disclosure yet retains qualified original consent history.
