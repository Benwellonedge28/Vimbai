<!-- Qualify partition recovery in compliance synchronisation; planned design only, no implementation claimed. -->

# Ownership

This file owns partition recovery administrative evidence status, stable source links and retained decisions in compliance synchronisation.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Atomic owned effects and outcomes when supported; unknown uses original operation lookup. Offline grant cannot survive revocation. Verify snapshot record lineage and exact scope before cutover; equal counts and checksum validity alone cannot qualify history. For partition recovery reconcile original operation and scoped current edition; no repeated effects while outcome is unknown and do not qualify from transport success. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped synchronisation source references
   ↓
Qualify partition recovery in compliance synchronisation
   ↓
Authorized compliance synchronisation reviewer
~~~

# Scalability

Page by the stable partition recovery identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior partition recovery readback state unchanged. Never infer a pass.

# Serialization

Version `OperationId`, `Scope`, `Fence`, `RecordRevision`, `SourceRef`, `EvidenceReceipt`, `SnapshotId`, `MappingEdition`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At Rev176 S, verify the exact partition recovery evidence and independent status. An authorized case update commits, reply lost; recover same result once. Changed source lineage with equal counts blocks migration and no closed case is silently rewritten.
