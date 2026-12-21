<!-- Qualify recurrence assessment in audit findings / classification; planned design only, no implementation claimed. -->

# Ownership

This file owns recurrence assessment evidence, qualification and historical references in findings / classification.

# Does not own

This file does not own external determinations, mutation of source-owner records, cash movement, operational action, access granting or Ledger posting.

# Invariants

Administrative evidence only: compare observed records and prove their scope; do not execute the referenced workflow. The source companion specifies: Severity requires criteria and observed impact; proposed, claimed implemented and independently verified remedies are different. An open or recurring issue must not disappear from aggregate counts. Keep recurrence assessment scoped to the named procedure and assertion; NotRun, incomplete and verified negative outcomes are separate states. Keep this findings / classification outcome distinct from downstream owner commitments.

# Integration

~~~text
Qualified findings / classification input for recurrence assessment
   ↓
Qualify recurrence assessment in audit findings / classification
   ↓
Authorized audit findings / classification reviewer
~~~

# Scalability

Page recurrence assessment by stable authorized scope and recorded revision; expose incomplete results without implied qualification.

# Determinism

Compare the exact recurrence assessment evidence edition and original source reference at the pinned scope; keep earlier cuts reproducible.

# Resource safety

Use safe Rust contracts and minimal scoped references; do not disclose protected source detail or proceed with unavailable authority.

# Errors

UnavailableEvidence or ScopeConflict leaves prior recurrence assessment unchanged; NotRun remains distinct from a qualified or observed outcome.

# Serialization

Version `FindingId`, `SeverityEdition`, `Revision`, `ManagementActionRef`, `RetestRef`, `IndependentReviewer`, `Status`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** Exercise Rev176 L against the named recurrence assessment evidence kind: Management marks a correction complete. A subsequent independent control retest still fails, so the finding remains open; informational severity remains counted.
