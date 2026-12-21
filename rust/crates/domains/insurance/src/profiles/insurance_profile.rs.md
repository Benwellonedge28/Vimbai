<!-- Qualify insurance profile in insurance profiles; planned design only, no implementation claimed. -->

# Ownership

This file owns insurance profile evidence, qualification and historical references in profiles.

# Does not own

This file does not own external determinations, mutation of source-owner records, cash movement, operational action, access granting or Ledger posting.

# Invariants

Administrative evidence only: compare observed records and prove their scope; do not execute the referenced workflow. The source companion specifies: Product terms and party roles are versioned separately; an identity match does not prove policyholder or beneficiary authority. For insurance profile, pin the profiles record and its effective interval. Linked reference or upstream status does not advance a downstream state without its owner evidence. Keep this profiles outcome distinct from downstream owner commitments.

# Integration

~~~text
Qualified profiles input for insurance profile
   ↓
Qualify insurance profile in insurance profiles
   ↓
Authorized insurance profiles reviewer
~~~

# Scalability

Page insurance profile by stable authorized scope and recorded revision; expose incomplete results without implied qualification.

# Determinism

Compare the exact insurance profile evidence edition and original source reference at the pinned scope; keep earlier cuts reproducible.

# Resource safety

Use safe Rust contracts and minimal scoped references; do not disclose protected source detail or proceed with unavailable authority.

# Errors

UnavailableEvidence or ScopeConflict leaves prior insurance profile unchanged; NotRun remains distinct from a qualified or observed outcome.

# Serialization

Version `product_edition`, `party_role`, `policy_scope`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Exercise Rev176 I01 against the named insurance profile evidence kind: An agent for Book A references the same party in Book B; admission refuses the role without creating a policy or disclosing Book B.
