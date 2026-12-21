<!-- Qualify source reference in risk evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns source reference evidence, qualification and historical references in evidence.

# Does not own

This file does not own external determinations, mutation of source-owner records, cash movement, operational action, access granting or Ledger posting.

# Invariants

Administrative evidence only: compare observed records and prove their scope; do not execute the referenced workflow. The source companion specifies: Use read-authorized source IDs and minimum disclosure; hold protected raw holdings outside consumer report. Keep this evidence outcome distinct from downstream owner commitments.

# Integration

~~~text
Qualified evidence input for source reference
   ↓
Qualify source reference in risk evidence
   ↓
Authorized risk evidence reviewer
~~~

# Scalability

Page source reference by stable authorized scope and recorded revision; expose incomplete results without implied qualification.

# Determinism

Compare the exact source reference evidence edition and original source reference at the pinned scope; keep earlier cuts reproducible.

# Resource safety

Use safe Rust contracts and minimal scoped references; do not disclose protected source detail or proceed with unavailable authority.

# Errors

UnavailableEvidence or ScopeConflict leaves prior source reference unchanged; NotRun remains distinct from a qualified or observed outcome.

# Serialization

Version persisted or exchanged evidence. Bind scope, currency, applicable horizon, revision and original operation reference. Do not serialize credentials; transient state has no independent wire format.

# Testing

**Proposed; NotRun.** Retain original per-file fixture IR71-16: A risk viewer requests one Book’s aggregate while another Book's protected holdings exist. Expected: Exclude unauthorized positions, explanations and source identifiers; log only allowed scoped evidence. Exercise Rev176 R06 against the named source reference evidence kind: Equal risk counts with swapped evidence fail cutover. A lost acknowledgement after durable treatment record creation does not produce a second treatment entry.
