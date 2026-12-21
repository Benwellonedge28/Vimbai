<!-- Qualify claims completeness in audit insurance audit; planned design only, no implementation claimed. -->

# Ownership

This file owns claims completeness administrative evidence status, stable source links and retained decisions in audit insurance audit.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Maintain the source owner’s lifecycle distinctions. A plan, recorded movement, cash observation and final authorization are not interchangeable. Audit verifies them without rewriting or settling source records. For claims completeness, bind continuation to the qualified scope, snapshot, cursor and filters; do not certify completeness until authorized coverage is reconciled. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped insurance audit source references
   ↓
Qualify claims completeness in audit insurance audit
   ↓
Authorized audit insurance audit reviewer
~~~

# Scalability

Page by the stable claims completeness identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior claims completeness readback state unchanged. Never infer a pass.

# Serialization

Version `AuditSubject`, `SourceOwner`, `AssertionId`, `MovementOrEventRef`, `EvidenceRevision`, `Observation`, `Currency`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** Extend [I03](../../../insurance/INSURANCE-ACCEPTANCE-164.md#i03) with this independently seeded, synthetic Audit assertion:

Qualify one USD80 adjudicated claim while a second required claim record is absent. Report incomplete population and distinguish decision coverage from settlement coverage.

Record the frozen scope, original owner evidence and observed disposition. Audit must not mutate the source records, make payments, or post adjustments.
