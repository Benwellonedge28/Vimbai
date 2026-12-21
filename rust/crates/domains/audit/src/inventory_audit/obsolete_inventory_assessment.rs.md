<!-- Qualify obsolete inventory assessment in audit inventory audit; planned design only, no implementation claimed. -->

# Ownership

This file owns obsolete inventory assessment administrative evidence status, stable source links and retained decisions in audit inventory audit.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Maintain the source owner’s lifecycle distinctions. A plan, recorded movement, cash observation and final authorization are not interchangeable. Audit verifies them without rewriting or settling source records. Keep obsolete inventory assessment scoped to the named procedure and assertion; NotRun, incomplete and verified negative outcomes are separate states. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped inventory audit source references
   ↓
Qualify obsolete inventory assessment in audit inventory audit
   ↓
Authorized audit inventory audit reviewer
~~~

# Scalability

Page by the stable obsolete inventory assessment identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior obsolete inventory assessment readback state unchanged. Never infer a pass.

# Serialization

Version `AuditSubject`, `SourceOwner`, `AssertionId`, `MovementOrEventRef`, `EvidenceRevision`, `Observation`, `Currency`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** Extend [F](../../../inventory/INVENTORY-ACCEPTANCE-160.md#f) with this independently seeded, synthetic Audit assertion:

A held lot is not automatically obsolete. Evidence ties the hold to that lot and linked descendants; an unrelated lot is separately assessed and no write-down is created.

Record the frozen scope, original owner evidence and observed disposition. Audit must not mutate the source records, make payments, or post adjustments.
