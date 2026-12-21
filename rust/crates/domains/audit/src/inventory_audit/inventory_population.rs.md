<!-- Qualify inventory population in audit inventory audit; planned design only, no implementation claimed. -->

# Ownership

This file owns inventory population administrative evidence status, stable source links and retained decisions in audit inventory audit.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Maintain the source owner’s lifecycle distinctions. A plan, recorded movement, cash observation and final authorization are not interchangeable. Audit verifies them without rewriting or settling source records. Keep the inventory population value attached to the qualified inventory audit work record; presence alone does not cover another scope, assertion, period or status. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped inventory audit source references
   ↓
Qualify inventory population in audit inventory audit
   ↓
Authorized audit inventory audit reviewer
~~~

# Scalability

Page by the stable inventory population identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior inventory population readback state unchanged. Never infer a pass.

# Serialization

Version `AuditSubject`, `SourceOwner`, `AssertionId`, `MovementOrEventRef`, `EvidenceRevision`, `Observation`, `Currency`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** Extend [K](../../../inventory/INVENTORY-ACCEPTANCE-160.md#k) with this independently seeded, synthetic Audit assertion:

Freeze the population by location and lot IDs. Equal totals after swapped lots fail membership verification; no replacement snapshot advances the review.

Record the frozen scope, original owner evidence and observed disposition. Audit must not mutate the source records, make payments, or post adjustments.
