<!-- Qualify provenance in risk evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns provenance evidence, qualification and historical references in evidence.

# Does not own

This file does not own external determinations, mutation of source-owner records, cash movement, operational action, access granting or Ledger posting.

# Invariants

Administrative evidence only: compare observed records and prove their scope; do not execute the referenced workflow. The source companion specifies: Qualified report output holds exact evidence edition, not proof of settlement, legal compliance or control execution. Apply disclosure policy at read and delivery. For provenance, bind the evidence record to its stable scope, source edition and effective interval. A linked record cannot establish a downstream fact without independent evidence. Keep this evidence outcome distinct from downstream owner commitments.

# Integration

~~~text
Qualified evidence input for provenance
   ↓
Qualify provenance in risk evidence
   ↓
Authorized risk evidence reviewer
~~~

# Scalability

Page provenance by stable authorized scope and recorded revision; expose incomplete results without implied qualification.

# Determinism

Compare the exact provenance evidence edition and original source reference at the pinned scope; keep earlier cuts reproducible.

# Resource safety

Use safe Rust contracts and minimal scoped references; do not disclose protected source detail or proceed with unavailable authority.

# Errors

UnavailableEvidence or ScopeConflict leaves prior provenance unchanged; NotRun remains distinct from a qualified or observed outcome.

# Serialization

Version `report_revision`, `evidence_ref`, `case_scope`, `authority_ref`, `event_id`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Exercise Rev176 R05 against the named provenance evidence kind: An approved risk report is revoked for a recipient before handoff; no title or payload leaks, and approval remains historically recorded.
