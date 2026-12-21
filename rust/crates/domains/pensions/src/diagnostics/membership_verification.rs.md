<!-- Qualify membership verification in pensions diagnostics; planned design only, no implementation claimed. -->

# Ownership

This file owns membership verification evidence, qualification and historical references in diagnostics.

# Does not own

This file does not own external determinations, mutation of source-owner records, cash movement, operational action, access granting or Ledger posting.

# Invariants

Administrative evidence only: compare observed records and prove their scope; do not execute the referenced workflow. The source companion specifies: Recheck approved recipient, period and content version at issue and delivery; projections and verified statement facts remain labeled. For membership verification, preserve scoped stable IDs and effective relationship intervals; names and document presence cannot replace the applicable relationship evidence. Keep this diagnostics outcome distinct from downstream owner commitments.

# Integration

~~~text
Qualified diagnostics input for membership verification
   ↓
Qualify membership verification in pensions diagnostics
   ↓
Authorized pensions diagnostics reviewer
~~~

# Scalability

Page membership verification by stable authorized scope and recorded revision; expose incomplete results without implied qualification.

# Determinism

Compare the exact membership verification evidence edition and original source reference at the pinned scope; keep earlier cuts reproducible.

# Resource safety

Use safe Rust contracts and minimal scoped references; do not disclose protected source detail or proceed with unavailable authority.

# Errors

UnavailableEvidence or ScopeConflict leaves prior membership verification unchanged; NotRun remains distinct from a qualified or observed outcome.

# Serialization

Version `report_revision`, `access_decision_ref`, `approval_ref`, `delivery_receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Exercise Rev176 P07 against the named membership verification evidence kind: A beneficiary was authorized at report generation but is revoked before delivery; do not disclose report bytes or metadata, and retain the original review evidence.
