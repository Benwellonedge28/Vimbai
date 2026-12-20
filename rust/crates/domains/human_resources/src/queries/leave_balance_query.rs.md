<!-- Qualify leave balance query in human resources queries; planned design only, no implementation claimed. -->

# Ownership

This file owns leave balance query administrative evidence, qualification and original identity links in human resources queries.

# Does not own

This file does not own issuance of grants or identity credentials, HR decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative read/evidence qualification only. One scoped effect per operation ID and payload. Offline observations stay provisional until authorized owner accepts; acknowledgement does not commit. Use scoped snapshots and explicit completeness; retry by original identity only. Carry leave balance query as an explicit scoped element of the queries contract. Retain declared source and distinction between requested, approved, accepted and incomplete. Keep leave balance query status separate from owner-confirmed effects.

# Integration

~~~text
Qualified scoped queries source references
   ↓
Qualify leave balance query in human resources queries
   ↓
Authorized human resources queries reviewer
~~~

# Scalability

Use scope-bound indexed pages against one recorded cut and clearly label incomplete leave balance query evidence.

# Determinism

Freeze authoritative scope, effective and recorded dates, evidence version and original operation identity.

# Resource safety

Use safe Rust contracts with explicit budgets; check viewer purpose and redact protected details or foreign records.

# Errors

EvidenceMissing, ScopeConflict or outcome unknown leaves earlier leave balance query evidence untouched; never promote to a pass.

# Serialization

Version `OperationId`, `Scope`, `Fence`, `ExpectedRevision`, `EffectiveTime`, `CommitReceipt`, `SnapshotId`, `Cursor`, `Outcome`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** At Rev176 R, prove exactly the leave balance query input and qualification status. Commit a reviewed time correction then lose the reply. Resolve the original receipt and do not apply again. A revoked offline assignment cannot make previously queued changes official.
