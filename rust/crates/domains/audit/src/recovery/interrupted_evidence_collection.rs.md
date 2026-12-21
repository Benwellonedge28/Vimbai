<!-- Qualify interrupted evidence collection in audit recovery; planned design only, no implementation claimed. -->

# Ownership

This file owns interrupted evidence collection administrative evidence status, stable source links and retained decisions in audit recovery.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Separate provisional, accepted, applied and independently verified. Commit effect and outcome together when persistence qualifies. Lost reply must resolve using original scoped ID, never assert success or invent a new operation. For interrupted evidence collection, reconcile the original operation ID and exact authorizing scope before repeating work. A delivery receipt or stopped worker alone cannot confirm a durable audited effect. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped recovery source references
   ↓
Qualify interrupted evidence collection in audit recovery
   ↓
Authorized audit recovery reviewer
~~~

# Scalability

Page by the stable interrupted evidence collection identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior interrupted evidence collection readback state unchanged. Never infer a pass.

# Serialization

Version `OperationId`, `Scope`, `ExpectedRevision`, `CommitReceipt`, `SyncStatus`, `Cursor`, `Outcome`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** At Rev176 K, verify the exact interrupted evidence collection evidence and independent status. Commit evidence collection, lose response and resume from original operation. The same receipt and one evidence link return. Revoking scope before reconnect blocks finalizing later provisional work.
