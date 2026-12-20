<!-- Qualify service history import in pensions interoperability / imports; planned design only, no implementation claimed. -->

# Ownership

This file owns service history import evidence, qualification and historical references in interoperability / imports.

# Does not own

This file does not own external determinations, mutation of source-owner records, cash movement, operational action, access granting or Ledger posting.

# Invariants

Administrative evidence only: compare observed records and prove their scope; do not execute the referenced workflow. The source companion specifies: Restored records are not writer authority. Preserve exact source identity and original operation across retries and cutover. For service history import, pin the interoperability / imports record and its effective interval. Linked reference or upstream status does not advance a downstream state without its owner evidence. Keep this interoperability / imports outcome distinct from downstream owner commitments.

# Integration

~~~text
Qualified interoperability / imports input for service history import
   ↓
Qualify service history import in pensions interoperability / imports
   ↓
Authorized pensions interoperability / imports reviewer
~~~

# Scalability

Page service history import by stable authorized scope and recorded revision; expose incomplete results without implied qualification.

# Determinism

Compare the exact service history import evidence edition and original source reference at the pinned scope; keep earlier cuts reproducible.

# Resource safety

Use safe Rust contracts and minimal scoped references; do not disclose protected source detail or proceed with unavailable authority.

# Errors

UnavailableEvidence or ScopeConflict leaves prior service history import unchanged; NotRun remains distinct from a qualified or observed outcome.

# Serialization

Version `source_identity`, `target_identity`, `original_operation_id`, `writer_epoch`, `resume_cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Exercise Rev176 P08 against the named service history import evidence kind: Record counts agree but two members' balances were swapped; block cutover. A replay after losing a committed reply must return the original allocation without a second change.
