<!-- Qualify withdrawals in pensions schemes / rules; planned design only, no implementation claimed. -->

# Ownership

This file owns withdrawals evidence, qualification and historical references in schemes / rules.

# Does not own

This file does not own external determinations, mutation of source-owner records, cash movement, operational action, access granting or Ledger posting.

# Invariants

Administrative evidence only: compare observed records and prove their scope; do not execute the referenced workflow. The source companion specifies: Bind service and eligibility to dated, independently sourced evidence. Sponsor relationship, membership and beneficiary authority are different. For withdrawals, pin the schemes / rules record and its effective interval. Linked reference or upstream status does not advance a downstream state without its owner evidence. Keep this schemes / rules outcome distinct from downstream owner commitments.

# Integration

~~~text
Qualified schemes / rules input for withdrawals
   ↓
Qualify withdrawals in pensions schemes / rules
   ↓
Authorized pensions schemes / rules reviewer
~~~

# Scalability

Page withdrawals by stable authorized scope and recorded revision; expose incomplete results without implied qualification.

# Determinism

Compare the exact withdrawals evidence edition and original source reference at the pinned scope; keep earlier cuts reproducible.

# Resource safety

Use safe Rust contracts and minimal scoped references; do not disclose protected source detail or proceed with unavailable authority.

# Errors

UnavailableEvidence or ScopeConflict leaves prior withdrawals unchanged; NotRun remains distinct from a qualified or observed outcome.

# Serialization

Version `scheme_revision`, `member_ref`, `service_interval`, `eligibility_basis`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Exercise Rev176 P01 against the named withdrawals evidence kind: An employment correction overlaps previously credited service; retain both facts, resolve overlap before award, and never silently double the credited duration.
