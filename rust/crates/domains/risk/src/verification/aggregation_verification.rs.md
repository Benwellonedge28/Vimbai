<!-- Qualify aggregation verification in risk verification; planned design only, no implementation claimed. -->

# Ownership

This file owns aggregation verification evidence, qualification and historical references in verification.

# Does not own

This file does not own external determinations, mutation of source-owner records, cash movement, operational action, access granting or Ledger posting.

# Invariants

Administrative evidence only: compare observed records and prove their scope; do not execute the referenced workflow. The source companion specifies: Preserve evidence links and historical treatment decisions through migration. Restoring projection data does not grant access; repeated operations resolve by original scoped ID. For aggregation verification, bind the verification record to its stable scope, source edition and effective interval. A linked record cannot establish a downstream fact without independent evidence. Keep this verification outcome distinct from downstream owner commitments.

# Integration

~~~text
Qualified verification input for aggregation verification
   ↓
Qualify aggregation verification in risk verification
   ↓
Authorized risk verification reviewer
~~~

# Scalability

Page aggregation verification by stable authorized scope and recorded revision; expose incomplete results without implied qualification.

# Determinism

Compare the exact aggregation verification evidence edition and original source reference at the pinned scope; keep earlier cuts reproducible.

# Resource safety

Use safe Rust contracts and minimal scoped references; do not disclose protected source detail or proceed with unavailable authority.

# Errors

UnavailableEvidence or ScopeConflict leaves prior aggregation verification unchanged; NotRun remains distinct from a qualified or observed outcome.

# Serialization

Version `original_operation_id`, `scope_ref`, `source_id`, `target_id`, `checkpoint`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Exercise Rev176 R06 against the named aggregation verification evidence kind: Equal risk counts with swapped evidence fail cutover. A lost acknowledgement after durable treatment record creation does not produce a second treatment entry.
