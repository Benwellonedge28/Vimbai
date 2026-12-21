<!-- Qualify control scope in compliance controls; planned design only, no implementation claimed. -->

# Ownership

This file owns control scope evidence, qualification and historical references in controls.

# Does not own

This file does not own external determinations, mutation of source-owner records, cash movement, operational action, access granting or Ledger posting.

# Invariants

Administrative evidence only: compare observed records and prove their scope; do not execute the referenced workflow. The source companion specifies: Design, present implementation and observed operating effectiveness are separate. Empty/unknown test is not a pass. Use approved method and bounded typed rule evaluation; no arbitrary execution or offensive testing. Audit retains assurance ownership. For control scope, require qualified source, scope, method, cutoff and completeness. Evidence presence alone and an empty sample cannot qualify a passed control. Keep this controls outcome distinct from downstream owner commitments.

# Integration

~~~text
Qualified controls input for control scope
   ↓
Qualify control scope in compliance controls
   ↓
Authorized compliance controls reviewer
~~~

# Scalability

Page control scope by stable authorized scope and recorded revision; expose incomplete results without implied qualification.

# Determinism

Compare the exact control scope evidence edition and original source reference at the pinned scope; keep earlier cuts reproducible.

# Resource safety

Use safe Rust contracts and minimal scoped references; do not disclose protected source detail or proceed with unavailable authority.

# Errors

UnavailableEvidence or ScopeConflict leaves prior control scope unchanged; NotRun remains distinct from a qualified or observed outcome.

# Serialization

Version `ControlId`, `Scope`, `ApprovedMethod`, `ControlRevision`, `PopulationRef`, `SampleCount`, `ObservedEvidence`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Exercise Rev176 L against the named control scope evidence kind: A control has zero sampled operations and, separately, a configured approved design. Operating effectiveness remains NotRun; configured threshold does not change missing evidence into pass.
