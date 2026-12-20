<!-- Qualify assessment criteria in compliance assessments; planned design only, no implementation claimed. -->

# Ownership

This file owns assessment criteria evidence, qualification and historical references in assessments.

# Does not own

This file does not own external determinations, mutation of source-owner records, cash movement, operational action, access granting or Ledger posting.

# Invariants

Administrative evidence only: compare observed records and prove their scope; do not execute the referenced workflow. The source companion specifies: Bind normative rule version and evaluation method; changes cannot overwrite issued assessment evidence. Keep this assessments outcome distinct from downstream owner commitments.

# Integration

~~~text
Qualified assessments input for assessment criteria
   ↓
Qualify assessment criteria in compliance assessments
   ↓
Authorized compliance assessments reviewer
~~~

# Scalability

Page assessment criteria by stable authorized scope and recorded revision; expose incomplete results without implied qualification.

# Determinism

Compare the exact assessment criteria evidence edition and original source reference at the pinned scope; keep earlier cuts reproducible.

# Resource safety

Use safe Rust contracts and minimal scoped references; do not disclose protected source detail or proceed with unavailable authority.

# Errors

UnavailableEvidence or ScopeConflict leaves prior assessment criteria unchanged; NotRun remains distinct from a qualified or observed outcome.

# Serialization

For persisted or transmitted evidence, bind record kind and format version, tenant and Book, immutable operation ID, applicable measurement or obligation revision, and owner evidence reference. Store secrets by protected reference only. For transient state, use no separate wire or storage format.

# Testing

**Proposed; NotRun.** Retain original per-file fixture EC69-09: An applicability rule expects turnover and legal entity class, but one is missing. Expected: State pending instead of not applicable. Conflicting qualified sources remain conflicting until approved review. Exercise Rev176 K against the named assessment criteria evidence kind: The same control text appears in two framework editions needing different scopes. Without approved applicability and effective date neither qualifies a finding or grant.
