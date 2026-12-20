<!-- Qualify automatic renewal in insurance policy / renewal; planned design only, no implementation claimed. -->

# Ownership

This file owns automatic renewal evidence, qualification and historical references in policy / renewal.

# Does not own

This file does not own external determinations, mutation of source-owner records, cash movement, operational action, access granting or Ledger posting.

# Invariants

Administrative evidence only: compare observed records and prove their scope; do not execute the referenced workflow. The source companion specifies: A quote or premium assessment is not binding coverage or observed receipt; pin the incident-effective policy edition. For automatic renewal, carry reason and decision edition, applying only to the effective scope; correction or appeal creates a linked record and cannot delete prior evidence. Keep this policy / renewal outcome distinct from downstream owner commitments.

# Integration

~~~text
Qualified policy / renewal input for automatic renewal
   ↓
Qualify automatic renewal in insurance policy / renewal
   ↓
Authorized insurance policy / renewal reviewer
~~~

# Scalability

Page automatic renewal by stable authorized scope and recorded revision; expose incomplete results without implied qualification.

# Determinism

Compare the exact automatic renewal evidence edition and original source reference at the pinned scope; keep earlier cuts reproducible.

# Resource safety

Use safe Rust contracts and minimal scoped references; do not disclose protected source detail or proceed with unavailable authority.

# Errors

UnavailableEvidence or ScopeConflict leaves prior automatic renewal unchanged; NotRun remains distinct from a qualified or observed outcome.

# Serialization

Version `policy_revision`, `coverage_window`, `quote_ref`, `limit_kind`, `exact_money`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Exercise Rev176 I02 against the named automatic renewal evidence kind: A quoted USD100 premium remains unchanged after repricing; a mere quote grants no coverage. A bound policy with explicit zero limit covers zero, while an unknown limit blocks decision.
