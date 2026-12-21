<!-- Qualify deductible application in insurance claims / assessment; planned design only, no implementation claimed. -->

# Ownership

This file owns deductible application evidence, qualification and historical references in claims / assessment.

# Does not own

This file does not own external determinations, mutation of source-owner records, cash movement, operational action, access granting or Ledger posting.

# Invariants

Administrative evidence only: compare observed records and prove their scope; do not execute the referenced workflow. The source companion specifies: Apply declared deductible basis once with exact amount and allocation evidence. Keep this claims / assessment outcome distinct from downstream owner commitments.

# Integration

~~~text
Qualified claims / assessment input for deductible application
   ↓
Qualify deductible application in insurance claims / assessment
   ↓
Authorized insurance claims / assessment reviewer
~~~

# Scalability

Page deductible application by stable authorized scope and recorded revision; expose incomplete results without implied qualification.

# Determinism

Compare the exact deductible application evidence edition and original source reference at the pinned scope; keep earlier cuts reproducible.

# Resource safety

Use safe Rust contracts and minimal scoped references; do not disclose protected source detail or proceed with unavailable authority.

# Errors

UnavailableEvidence or ScopeConflict leaves prior deductible application unchanged; NotRun remains distinct from a qualified or observed outcome.

# Serialization

For persisted or transmitted evidence, bind record kind and format version, tenant and Book, immutable operation ID, applicable policy or pension scheme revision, and owner evidence reference. Store secrets by protected reference only. For transient state, use no separate wire or storage format.

# Testing

**Proposed; NotRun.** Retain original per-file fixture IPX02: Three policies encode zero limit, explicitly uncapped limit and unknown limit. Expected: Zero pays none under a zero-cap fixture; uncapped uses remaining terms; unknown blocks qualification. Legacy zero meaning is preserved separately. Exercise Rev176 I03 against the named deductible application evidence kind: Approve USD80 after adjudicating USD100; the sum of verified receipts remains USD0 until receipt evidence arrives. A later partial USD30 receipt leaves USD50 unsettled; replaying it leaves USD50.
