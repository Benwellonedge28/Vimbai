<!-- Qualify appropriateness in audit evidence / assessment; planned design only, no implementation claimed. -->

# Ownership

This file owns appropriateness evidence, qualification and historical references in evidence / assessment.

# Does not own

This file does not own external determinations, mutation of source-owner records, cash movement, operational action, access granting or Ledger posting.

# Invariants

Administrative evidence only: compare observed records and prove their scope; do not execute the referenced workflow. The source companion specifies: Identify original evidence and exact revision; custody, origin, accuracy, sufficiency and completeness are independent. Contradictory or partially collected evidence stays visible and cannot silently qualify a conclusion. Keep the appropriateness value attached to the qualified evidence / assessment work record; presence alone does not cover another scope, assertion, period or status. Keep this evidence / assessment outcome distinct from downstream owner commitments.

# Integration

~~~text
Qualified evidence / assessment input for appropriateness
   ↓
Qualify appropriateness in audit evidence / assessment
   ↓
Authorized audit evidence / assessment reviewer
~~~

# Scalability

Page appropriateness by stable authorized scope and recorded revision; expose incomplete results without implied qualification.

# Determinism

Compare the exact appropriateness evidence edition and original source reference at the pinned scope; keep earlier cuts reproducible.

# Resource safety

Use safe Rust contracts and minimal scoped references; do not disclose protected source detail or proceed with unavailable authority.

# Errors

UnavailableEvidence or ScopeConflict leaves prior appropriateness unchanged; NotRun remains distinct from a qualified or observed outcome.

# Serialization

Version `EvidenceId`, `IssuerRef`, `SourceRevision`, `ReceiptRef`, `CustodyLink`, `AssertionRef`, `CoverageStatus`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** Exercise Rev176 C against the named appropriateness evidence kind: Collect 8 of 10 expected source references and have valid integrity metadata on all eight. Completeness remains incomplete and neither two missing items nor a custody gap can be ignored.
