<!-- Qualify audit report definition in audit reporting; planned design only, no implementation claimed. -->

# Ownership

This file owns audit report definition evidence, qualification and historical references in reporting.

# Does not own

This file does not own external determinations, mutation of source-owner records, cash movement, operational action, access granting or Ledger posting.

# Invariants

Administrative evidence only: compare observed records and prove their scope; do not execute the referenced workflow. The source companion specifies: Separate generated, approved, issued, transmitted and accepted reports. An alert or event alone cannot establish a finding. Pin completeness cutoff for continuous observations and never silently replace issued material. Keep the audit report definition value attached to the qualified reporting work record; presence alone does not cover another scope, assertion, period or status. Keep this reporting outcome distinct from downstream owner commitments.

# Integration

~~~text
Qualified reporting input for audit report definition
   ↓
Qualify audit report definition in audit reporting
   ↓
Authorized audit reporting reviewer
~~~

# Scalability

Page audit report definition by stable authorized scope and recorded revision; expose incomplete results without implied qualification.

# Determinism

Compare the exact audit report definition evidence edition and original source reference at the pinned scope; keep earlier cuts reproducible.

# Resource safety

Use safe Rust contracts and minimal scoped references; do not disclose protected source detail or proceed with unavailable authority.

# Errors

UnavailableEvidence or ScopeConflict leaves prior audit report definition unchanged; NotRun remains distinct from a qualified or observed outcome.

# Serialization

Version `ReportId`, `SnapshotId`, `Edition`, `Watermark`, `Coverage`, `ApprovalRef`, `DeliveryEvidence`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** Exercise Rev176 N against the named audit report definition evidence kind: Generate a report with complete local data and approve its edition. Delivery without receiver evidence stays SentUnconfirmed; a newly admitted record appears only in a later snapshot.
