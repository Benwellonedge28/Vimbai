<!-- Qualify synchronisation contract in audit synchronisation; planned design only, no implementation claimed. -->

# Ownership

This file owns synchronisation contract administrative evidence status, stable source links and retained decisions in audit synchronisation.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Separate provisional, accepted, applied and independently verified. Commit effect and outcome together when persistence qualifies. Lost reply must resolve using original scoped ID, never assert success or invent a new operation. Keep the synchronisation contract value attached to the qualified synchronisation work record; presence alone does not cover another scope, assertion, period or status. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped synchronisation source references
   ↓
Qualify synchronisation contract in audit synchronisation
   ↓
Authorized audit synchronisation reviewer
~~~

# Scalability

Page by the stable synchronisation contract identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior synchronisation contract readback state unchanged. Never infer a pass.

# Serialization

Version `OperationId`, `Scope`, `ExpectedRevision`, `CommitReceipt`, `SyncStatus`, `Cursor`, `Outcome`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** At Rev176 K, verify the exact synchronisation contract evidence and independent status. Commit evidence collection, lose response and resume from original operation. The same receipt and one evidence link return. Revoking scope before reconnect blocks finalizing later provisional work.
