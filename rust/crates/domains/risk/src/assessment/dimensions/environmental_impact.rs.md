<!-- Qualify environmental impact in risk assessment / dimensions; planned design only, no implementation claimed. -->

# Ownership

This file owns environmental impact evidence, qualification and historical references in assessment / dimensions.

# Does not own

This file does not own external determinations, mutation of source-owner records, cash movement, operational action, access granting or Ledger posting.

# Invariants

Administrative evidence only: compare observed records and prove their scope; do not execute the referenced workflow. The source companion specifies: Distinguish observed exposures, projections and simulated outcomes. Unsupported assumptions or missing coverage cannot yield sourced zero; outputs do not execute transactions or postings. For environmental impact, bind the assessment / dimensions record to its stable scope, source edition and effective interval. A linked record cannot establish a downstream fact without independent evidence. Keep this assessment / dimensions outcome distinct from downstream owner commitments.

# Integration

~~~text
Qualified assessment / dimensions input for environmental impact
   ↓
Qualify environmental impact in risk assessment / dimensions
   ↓
Authorized risk assessment / dimensions reviewer
~~~

# Scalability

Page environmental impact by stable authorized scope and recorded revision; expose incomplete results without implied qualification.

# Determinism

Compare the exact environmental impact evidence edition and original source reference at the pinned scope; keep earlier cuts reproducible.

# Resource safety

Use safe Rust contracts and minimal scoped references; do not disclose protected source detail or proceed with unavailable authority.

# Errors

UnavailableEvidence or ScopeConflict leaves prior environmental impact unchanged; NotRun remains distinct from a qualified or observed outcome.

# Serialization

Version `scenario_id`, `source_cutoff`, `exposure_ref`, `currency`, `method_ref`, `result_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Exercise Rev176 R02 against the named environmental impact evidence kind: USD100 measured exposure and EUR100 exposure have no approved FX basis. Keep both scoped amounts instead of collapsing into 200 or silently assuming a rate.
