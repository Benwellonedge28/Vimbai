<!-- Qualify performance evidence in audit investment audit; planned design only, no implementation claimed. -->

# Ownership

This file owns performance evidence administrative evidence status, stable source links and retained decisions in audit investment audit.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Maintain the source owner’s lifecycle distinctions. A plan, recorded movement, cash observation and final authorization are not interchangeable. Audit verifies them without rewriting or settling source records. Performance evidence retains qualified owner, subject, edition, origin, applicable coverage and review result. Evidence known to exist is not automatically sufficient or disclosable. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped investment audit source references
   ↓
Qualify performance evidence in audit investment audit
   ↓
Authorized audit investment audit reviewer
~~~

# Scalability

Page by the stable performance evidence identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior performance evidence readback state unchanged. Never infer a pass.

# Serialization

Version `AuditSubject`, `SourceOwner`, `AssertionId`, `MovementOrEventRef`, `EvidenceRevision`, `Observation`, `Currency`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** Extend [D139-C](../../../investment/INVESTMENT-ACCEPTANCE-139.md#d139-c) with this independently seeded, synthetic Audit assertion:

USD100 opening and qualified USD110 closing with no flows gives 10% on exact basis. Without end evidence return unavailable rather than legacy 8%, 0% or 10%.

Record the frozen scope, original owner evidence and observed disposition. Audit must not mutate the source records, make payments, or post adjustments.
