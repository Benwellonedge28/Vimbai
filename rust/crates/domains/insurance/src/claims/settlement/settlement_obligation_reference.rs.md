<!-- Qualify settlement obligation reference in insurance claims / settlement; planned design only, no implementation claimed. -->

# Ownership

This file owns settlement obligation reference evidence, qualification and historical references in claims / settlement.

# Does not own

This file does not own external determinations, mutation of source-owner records, cash movement, operational action, access granting or Ledger posting.

# Invariants

Administrative evidence only: compare observed records and prove their scope; do not execute the referenced workflow. The source companion specifies: Record assessment, adjudication, appeal, approved obligation and observed settlement as distinct, append-only facts. For settlement obligation reference, match original operation, counterparty scope, exact amount/currency and event edition to independent evidence; preserve residuals and apply a matched fact once. Keep this claims / settlement outcome distinct from downstream owner commitments.

# Integration

~~~text
Qualified claims / settlement input for settlement obligation reference
   ↓
Qualify settlement obligation reference in insurance claims / settlement
   ↓
Authorized insurance claims / settlement reviewer
~~~

# Scalability

Page settlement obligation reference by stable authorized scope and recorded revision; expose incomplete results without implied qualification.

# Determinism

Compare the exact settlement obligation reference evidence edition and original source reference at the pinned scope; keep earlier cuts reproducible.

# Resource safety

Use safe Rust contracts and minimal scoped references; do not disclose protected source detail or proceed with unavailable authority.

# Errors

UnavailableEvidence or ScopeConflict leaves prior settlement obligation reference unchanged; NotRun remains distinct from a qualified or observed outcome.

# Serialization

Version `incident_id`, `decision_revision`, `prior_decision_ref`, `settlement_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Exercise Rev176 I03 against the named settlement obligation reference evidence kind: Approve USD80 after adjudicating USD100; the sum of verified receipts remains USD0 until receipt evidence arrives. A later partial USD30 receipt leaves USD50 unsettled; replaying it leaves USD50.
