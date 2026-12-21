<!-- Qualify asset condition in audit asset audit; planned design only, no implementation claimed. -->

# Ownership

This file owns asset condition administrative evidence status, stable source links and retained decisions in audit asset audit.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Maintain the source owner’s lifecycle distinctions. A plan, recorded movement, cash observation and final authorization are not interchangeable. Audit verifies them without rewriting or settling source records. Keep the asset condition value attached to the qualified asset audit work record; presence alone does not cover another scope, assertion, period or status. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped asset audit source references
   ↓
Qualify asset condition in audit asset audit
   ↓
Authorized audit asset audit reviewer
~~~

# Scalability

Page by the stable asset condition identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior asset condition readback state unchanged. Never infer a pass.

# Serialization

Version `AuditSubject`, `SourceOwner`, `AssertionId`, `MovementOrEventRef`, `EvidenceRevision`, `Observation`, `Currency`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** Extend [A02](../../../assets/ASSETS-ACCEPTANCE-171.md#a02) with this independently seeded, synthetic Audit assertion:

An asset reaches scheduled residual while inspection remains outstanding. Mark condition unverified, not retired or serviceable; an independently accepted inspection for the exact component cut can support condition only. No posting or disposal is inferred.

Record the frozen scope, original owner evidence and observed disposition. Audit must not mutate the source records, make payments, or post adjustments.
