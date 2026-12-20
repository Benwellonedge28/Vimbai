<!-- Qualify workforce availability in human resources queries; planned design only, no implementation claimed. -->

# Ownership

This file owns workforce availability administrative evidence status, stable source links and retained decisions in human resources queries.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. One scoped effect per operation ID and payload. Offline observations stay provisional until authorized owner accepts; acknowledgement does not commit. Use scoped snapshots and explicit completeness; retry by original identity only. Carry workforce availability as an explicit scoped element of the queries contract. Retain declared source and distinction between requested, approved, accepted and incomplete. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped queries source references
   ↓
Qualify workforce availability in human resources queries
   ↓
Authorized human resources queries reviewer
~~~

# Scalability

Page by the stable workforce availability identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior workforce availability readback state unchanged. Never infer a pass.

# Serialization

Version `OperationId`, `Scope`, `Fence`, `ExpectedRevision`, `EffectiveTime`, `CommitReceipt`, `SnapshotId`, `Cursor`, `Outcome`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** At Rev176 R, verify the exact workforce availability evidence and independent status. Commit a reviewed time correction then lose the reply. Resolve the original receipt and do not apply again. A revoked offline assignment cannot make previously queued changes official.
