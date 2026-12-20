<!-- Qualify authorisation event in audit trail / categories; planned design only, no implementation claimed. -->

# Ownership

This file owns authorisation event administrative evidence status, stable source links and retained decisions in audit trail / categories.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. History binds scoped subject identity, predecessor, sequence and owner receipt. Exact redelivery is idempotent. Timestamp, correlation tag or event checksum alone neither qualifies authorship nor proves history complete. Validate recorded authorisation event against current assigned role, same revision and separation-of-duties rules; a draft or self-approval cannot qualify. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped trail / categories source references
   ↓
Qualify authorisation event in audit trail / categories
   ↓
Authorized audit trail / categories reviewer
~~~

# Scalability

Page by the stable authorisation event identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior authorisation event readback state unchanged. Never infer a pass.

# Serialization

Version `Scope`, `OriginalOperationId`, `EventId`, `Sequence`, `OwnerReceipt`, `SubjectRevision`, `PredecessorRef`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** At Rev176 H, verify the exact authorisation event evidence and independent status. Read a fixed history of 501 events in pages and verify the final stored sequence independently. A replay of operation 501 returns its original event; with a known gap the report is incomplete.
