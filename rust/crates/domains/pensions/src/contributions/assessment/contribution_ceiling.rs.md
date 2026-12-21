<!-- Qualify contribution ceiling in pensions contributions / assessment; planned design only, no implementation claimed. -->

# Ownership

This file owns contribution ceiling evidence, qualification and historical references in contributions / assessment.

# Does not own

This file does not own external determinations, mutation of source-owner records, cash movement, operational action, access granting or Ledger posting.

# Invariants

Administrative evidence only: compare observed records and prove their scope; do not execute the referenced workflow. The source companion specifies: Represent explicitly capped, uncapped and unknown; validate scope and basis before applying. Keep this contributions / assessment outcome distinct from downstream owner commitments.

# Integration

~~~text
Qualified contributions / assessment input for contribution ceiling
   ↓
Qualify contribution ceiling in pensions contributions / assessment
   ↓
Authorized pensions contributions / assessment reviewer
~~~

# Scalability

Page contribution ceiling by stable authorized scope and recorded revision; expose incomplete results without implied qualification.

# Determinism

Compare the exact contribution ceiling evidence edition and original source reference at the pinned scope; keep earlier cuts reproducible.

# Resource safety

Use safe Rust contracts and minimal scoped references; do not disclose protected source detail or proceed with unavailable authority.

# Errors

UnavailableEvidence or ScopeConflict leaves prior contribution ceiling unchanged; NotRun remains distinct from a qualified or observed outcome.

# Serialization

For persisted or transmitted evidence, bind record kind and format version, tenant and Book, immutable operation ID, applicable policy or pension scheme revision, and owner evidence reference. Store secrets by protected reference only. For transient state, use no separate wire or storage format.

# Testing

**Proposed; NotRun.** Retain original per-file fixture IPX09: Payroll deducts USD100; fund verifies only USD80 remitted. Expected: Preserve USD100 deducted, USD80 received, USD20 unmatched. Member allocation cannot total USD100 absent other verified funds. Exercise Rev176 P02 against the named contribution ceiling evidence kind: USD100 deducted and USD80 confirmed by fund leaves USD20 outstanding; apply USD80 once to the right member and leave any unallocated money visible.
