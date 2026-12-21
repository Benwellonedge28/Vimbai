<!-- Qualify lapse in insurance policy / termination; planned design only, no implementation claimed. -->

# Ownership

This file owns lapse evidence, qualification and historical references in policy / termination.

# Does not own

This file does not own external determinations, mutation of source-owner records, cash movement, operational action, access granting or Ledger posting.

# Invariants

Administrative evidence only: compare observed records and prove their scope; do not execute the referenced workflow. The source companion specifies: Require policy-specific rule and material evidence; missing premium reconciliation cannot be equated to lapse. Keep this policy / termination outcome distinct from downstream owner commitments.

# Integration

~~~text
Qualified policy / termination input for lapse
   ↓
Qualify lapse in insurance policy / termination
   ↓
Authorized insurance policy / termination reviewer
~~~

# Scalability

Page lapse by stable authorized scope and recorded revision; expose incomplete results without implied qualification.

# Determinism

Compare the exact lapse evidence edition and original source reference at the pinned scope; keep earlier cuts reproducible.

# Resource safety

Use safe Rust contracts and minimal scoped references; do not disclose protected source detail or proceed with unavailable authority.

# Errors

UnavailableEvidence or ScopeConflict leaves prior lapse unchanged; NotRun remains distinct from a qualified or observed outcome.

# Serialization

For persisted or transmitted evidence, bind record kind and format version, tenant and Book, immutable operation ID, applicable policy or pension scheme revision, and owner evidence reference. Store secrets by protected reference only. For transient state, use no separate wire or storage format.

# Testing

**Proposed; NotRun.** Retain original per-file fixture IPX01: Loss occurred before a later coverage endorsement was recorded. Expected: Evaluate under governing effective and recorded versions with explicit retroactive terms; both decisions remain reconstructible. Exercise Rev176 I02 against the named lapse evidence kind: A quoted USD100 premium remains unchanged after repricing; a mere quote grants no coverage. A bound policy with explicit zero limit covers zero, while an unknown limit blocks decision.
