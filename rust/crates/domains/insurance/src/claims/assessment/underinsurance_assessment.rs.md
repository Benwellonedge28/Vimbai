<!-- Qualify underinsurance assessment in insurance claims / assessment; planned design only, no implementation claimed. -->

# Ownership

This file owns underinsurance assessment evidence, qualification and historical references in claims / assessment.

# Does not own

This file does not own external determinations, mutation of source-owner records, cash movement, operational action, access granting or Ledger posting.

# Invariants

Administrative evidence only: compare observed records and prove their scope; do not execute the referenced workflow. The source companion specifies: Record assessment, adjudication, appeal, approved obligation and observed settlement as distinct, append-only facts. For underinsurance assessment, pin the claims / assessment record and its effective interval. Linked reference or upstream status does not advance a downstream state without its owner evidence. Keep this claims / assessment outcome distinct from downstream owner commitments.

# Integration

~~~text
Qualified claims / assessment input for underinsurance assessment
   ↓
Qualify underinsurance assessment in insurance claims / assessment
   ↓
Authorized insurance claims / assessment reviewer
~~~

# Scalability

Page underinsurance assessment by stable authorized scope and recorded revision; expose incomplete results without implied qualification.

# Determinism

Compare the exact underinsurance assessment evidence edition and original source reference at the pinned scope; keep earlier cuts reproducible.

# Resource safety

Use safe Rust contracts and minimal scoped references; do not disclose protected source detail or proceed with unavailable authority.

# Errors

UnavailableEvidence or ScopeConflict leaves prior underinsurance assessment unchanged; NotRun remains distinct from a qualified or observed outcome.

# Serialization

Version `incident_id`, `decision_revision`, `prior_decision_ref`, `settlement_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Exercise Rev176 I03 against the named underinsurance assessment evidence kind: Approve USD80 after adjudicating USD100; the sum of verified receipts remains USD0 until receipt evidence arrives. A later partial USD30 receipt leaves USD50 unsettled; replaying it leaves USD50.
