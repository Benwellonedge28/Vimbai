<!-- Qualify verification diagnostic in audit diagnostics; planned design only, no implementation claimed. -->

# Ownership

This file owns verification diagnostic evidence, qualification and historical references in diagnostics.

# Does not own

This file does not own external determinations, mutation of source-owner records, cash movement, operational action, access granting or Ledger posting.

# Invariants

Administrative evidence only: compare observed records and prove their scope; do not execute the referenced workflow. The source companion specifies: Every disclosure and export requires present permission, purpose, scoped fields and expected record version. A legal hold blocks disposal. Verify data and its access policy separately; never output hidden metadata or quietly restore revoked access. Verification diagnostic retains qualified owner, subject, edition, origin, applicable coverage and review result. Evidence known to exist is not automatically sufficient or disclosable. Keep this diagnostics outcome distinct from downstream owner commitments.

# Integration

~~~text
Qualified diagnostics input for verification diagnostic
   ↓
Qualify verification diagnostic in audit diagnostics
   ↓
Authorized audit diagnostics reviewer
~~~

# Scalability

Page verification diagnostic by stable authorized scope and recorded revision; expose incomplete results without implied qualification.

# Determinism

Compare the exact verification diagnostic evidence edition and original source reference at the pinned scope; keep earlier cuts reproducible.

# Resource safety

Use safe Rust contracts and minimal scoped references; do not disclose protected source detail or proceed with unavailable authority.

# Errors

UnavailableEvidence or ScopeConflict leaves prior verification diagnostic unchanged; NotRun remains distinct from a qualified or observed outcome.

# Serialization

Version `AccessDecisionRef`, `SubjectScope`, `Purpose`, `ManifestRef`, `RecipientRef`, `HoldRef`, `DispositionStatus`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** Exercise Rev176 P against the named verification diagnostic evidence kind: A hold prevents disposal despite expiry. A user whose grant was revoked after packaging cannot export that package or learn its protected names/counts. Use synthetic protected records.
