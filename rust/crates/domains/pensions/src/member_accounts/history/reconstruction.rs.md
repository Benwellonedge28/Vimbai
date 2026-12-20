<!-- Qualify reconstruction in pensions member accounts / history; planned design only, no implementation claimed. -->

# Ownership

This file owns reconstruction evidence, qualification and historical references in member accounts / history.

# Does not own

This file does not own external determinations, mutation of source-owner records, cash movement, operational action, access granting or Ledger posting.

# Invariants

Administrative evidence only: compare observed records and prove their scope; do not execute the referenced workflow. The source companion specifies: Replay stable movements at recorded cut and compare actual member joins to receipts, not just balances. Keep this member accounts / history outcome distinct from downstream owner commitments.

# Integration

~~~text
Qualified member accounts / history input for reconstruction
   ↓
Qualify reconstruction in pensions member accounts / history
   ↓
Authorized pensions member accounts / history reviewer
~~~

# Scalability

Page reconstruction by stable authorized scope and recorded revision; expose incomplete results without implied qualification.

# Determinism

Compare the exact reconstruction evidence edition and original source reference at the pinned scope; keep earlier cuts reproducible.

# Resource safety

Use safe Rust contracts and minimal scoped references; do not disclose protected source detail or proceed with unavailable authority.

# Errors

UnavailableEvidence or ScopeConflict leaves prior reconstruction unchanged; NotRun remains distinct from a qualified or observed outcome.

# Serialization

For persisted or transmitted evidence, bind record kind and format version, tenant and Book, immutable operation ID, applicable policy or pension scheme revision, and owner evidence reference. Store secrets by protected reference only. For transient state, use no separate wire or storage format.

# Testing

**Proposed; NotRun.** Retain original per-file fixture IPX15: A migration carries equal counts but assigns one contribution or claim receipt to another member or Book. Expected: Block activation, preserve correct active history; exact relationships, scope and receipt identities must match. Exercise Rev176 P08 against the named reconstruction evidence kind: Record counts agree but two members' balances were swapped; block cutover. A replay after losing a committed reply must return the original allocation without a second change.
