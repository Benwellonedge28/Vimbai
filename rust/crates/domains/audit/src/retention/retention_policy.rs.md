<!-- Qualify retention policy in audit retention; planned design only, no implementation claimed. -->

# Ownership

This file owns retention policy evidence, qualification and historical references in retention.

# Does not own

This file does not own external determinations, mutation of source-owner records, cash movement, operational action, access granting or Ledger posting.

# Invariants

Administrative evidence only: compare observed records and prove their scope; do not execute the referenced workflow. The source companion specifies: Every disclosure and export requires present permission, purpose, scoped fields and expected record version. A legal hold blocks disposal. Verify data and its access policy separately; never output hidden metadata or quietly restore revoked access. Qualify retention policy against current subject-level access, scope and purpose; withheld fields are not emitted as labels, counts or implicit metadata. Keep this retention outcome distinct from downstream owner commitments.

# Integration

~~~text
Qualified retention input for retention policy
   ↓
Qualify retention policy in audit retention
   ↓
Authorized audit retention reviewer
~~~

# Scalability

Page retention policy by stable authorized scope and recorded revision; expose incomplete results without implied qualification.

# Determinism

Compare the exact retention policy evidence edition and original source reference at the pinned scope; keep earlier cuts reproducible.

# Resource safety

Use safe Rust contracts and minimal scoped references; do not disclose protected source detail or proceed with unavailable authority.

# Errors

UnavailableEvidence or ScopeConflict leaves prior retention policy unchanged; NotRun remains distinct from a qualified or observed outcome.

# Serialization

Version `AccessDecisionRef`, `SubjectScope`, `Purpose`, `ManifestRef`, `RecipientRef`, `HoldRef`, `DispositionStatus`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** Exercise Rev176 P against the named retention policy evidence kind: A hold prevents disposal despite expiry. A user whose grant was revoked after packaging cannot export that package or learn its protected names/counts. Use synthetic protected records.
