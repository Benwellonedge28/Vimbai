<!-- Qualify financial institution in risk profiles; planned design only, no implementation claimed. -->

# Ownership

This file owns financial institution evidence, qualification and historical references in profiles.

# Does not own

This file does not own external determinations, mutation of source-owner records, cash movement, operational action, access granting or Ledger posting.

# Invariants

Administrative evidence only: compare observed records and prove their scope; do not execute the referenced workflow. The source companion specifies: Record identified threats to business objectives as reviewed observations, not confirmed loss or instructions. Proposed limits do not become approved controls without separate effective evidence. For financial institution, bind the profiles record to its stable scope, source edition and effective interval. A linked record cannot establish a downstream fact without independent evidence. Keep this profiles outcome distinct from downstream owner commitments.

# Integration

~~~text
Qualified profiles input for financial institution
   ↓
Qualify financial institution in risk profiles
   ↓
Authorized risk profiles reviewer
~~~

# Scalability

Page financial institution by stable authorized scope and recorded revision; expose incomplete results without implied qualification.

# Determinism

Compare the exact financial institution evidence edition and original source reference at the pinned scope; keep earlier cuts reproducible.

# Resource safety

Use safe Rust contracts and minimal scoped references; do not disclose protected source detail or proceed with unavailable authority.

# Errors

UnavailableEvidence or ScopeConflict leaves prior financial institution unchanged; NotRun remains distinct from a qualified or observed outcome.

# Serialization

Version `risk_id`, `model_edition`, `scope_id`, `appetite_ref`, `limit_version`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Exercise Rev176 R01 against the named financial institution evidence kind: Two Books define different approved limits; identical exposure does not borrow the other Book's thresholds or approvals.
