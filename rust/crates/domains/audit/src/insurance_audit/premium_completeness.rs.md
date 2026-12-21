<!-- Qualify premium completeness in audit insurance audit; planned design only, no implementation claimed. -->

# Ownership

This file owns premium completeness administrative evidence status, stable source links and retained decisions in audit insurance audit.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Maintain the source owner’s lifecycle distinctions. A plan, recorded movement, cash observation and final authorization are not interchangeable. Audit verifies them without rewriting or settling source records. For premium completeness, bind continuation to the qualified scope, snapshot, cursor and filters; do not certify completeness until authorized coverage is reconciled. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped insurance audit source references
   ↓
Qualify premium completeness in audit insurance audit
   ↓
Authorized audit insurance audit reviewer
~~~

# Scalability

Page by the stable premium completeness identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior premium completeness readback state unchanged. Never infer a pass.

# Serialization

Version `AuditSubject`, `SourceOwner`, `AssertionId`, `MovementOrEventRef`, `EvidenceRevision`, `Observation`, `Currency`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** Extend [I02](../../../insurance/INSURANCE-ACCEPTANCE-164.md#i02) with this independently seeded, synthetic Audit assertion:

On a population with two issued policies and one premium record, verify the one exact USD100 amount; the other missing item stays uncovered despite visible current quotes.

Record the frozen scope, original owner evidence and observed disposition. Audit must not mutate the source records, make payments, or post adjustments.
