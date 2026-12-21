<!-- Qualify legacy calculation adapter in pensions migration; planned design only, no implementation claimed. -->

# Ownership

This file owns legacy calculation adapter evidence, qualification and historical references in migration.

# Does not own

This file does not own external determinations, mutation of source-owner records, cash movement, operational action, access granting or Ledger posting.

# Invariants

Administrative evidence only: compare observed records and prove their scope; do not execute the referenced workflow. The source companion specifies: Restored records are not writer authority. Preserve exact source identity and original operation across retries and cutover. For legacy calculation adapter, pin the migration record and its effective interval. Linked reference or upstream status does not advance a downstream state without its owner evidence. Keep this migration outcome distinct from downstream owner commitments.

# Integration

~~~text
Qualified migration input for legacy calculation adapter
   ↓
Qualify legacy calculation adapter in pensions migration
   ↓
Authorized pensions migration reviewer
~~~

# Scalability

Page legacy calculation adapter by stable authorized scope and recorded revision; expose incomplete results without implied qualification.

# Determinism

Compare the exact legacy calculation adapter evidence edition and original source reference at the pinned scope; keep earlier cuts reproducible.

# Resource safety

Use safe Rust contracts and minimal scoped references; do not disclose protected source detail or proceed with unavailable authority.

# Errors

UnavailableEvidence or ScopeConflict leaves prior legacy calculation adapter unchanged; NotRun remains distinct from a qualified or observed outcome.

# Serialization

Version `source_identity`, `target_identity`, `original_operation_id`, `writer_epoch`, `resume_cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Exercise Rev176 P08 against the named legacy calculation adapter evidence kind: Record counts agree but two members' balances were swapped; block cutover. A replay after losing a committed reply must return the original allocation without a second change.
