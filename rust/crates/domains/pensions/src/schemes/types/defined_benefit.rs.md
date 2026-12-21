<!-- Qualify defined benefit in pensions schemes / types; planned design only, no implementation claimed. -->

# Ownership

This file owns defined benefit evidence, qualification and historical references in schemes / types.

# Does not own

This file does not own external determinations, mutation of source-owner records, cash movement, operational action, access granting or Ledger posting.

# Invariants

Administrative evidence only: compare observed records and prove their scope; do not execute the referenced workflow. The source companion specifies: Bind service and eligibility to dated, independently sourced evidence. Sponsor relationship, membership and beneficiary authority are different. For defined benefit, pin the schemes / types record and its effective interval. Linked reference or upstream status does not advance a downstream state without its owner evidence. Keep this schemes / types outcome distinct from downstream owner commitments.

# Integration

~~~text
Qualified schemes / types input for defined benefit
   ↓
Qualify defined benefit in pensions schemes / types
   ↓
Authorized pensions schemes / types reviewer
~~~

# Scalability

Page defined benefit by stable authorized scope and recorded revision; expose incomplete results without implied qualification.

# Determinism

Compare the exact defined benefit evidence edition and original source reference at the pinned scope; keep earlier cuts reproducible.

# Resource safety

Use safe Rust contracts and minimal scoped references; do not disclose protected source detail or proceed with unavailable authority.

# Errors

UnavailableEvidence or ScopeConflict leaves prior defined benefit unchanged; NotRun remains distinct from a qualified or observed outcome.

# Serialization

Version `scheme_revision`, `member_ref`, `service_interval`, `eligibility_basis`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Exercise Rev176 P01 against the named defined benefit evidence kind: An employment correction overlaps previously credited service; retain both facts, resolve overlap before award, and never silently double the credited duration.
