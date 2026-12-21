<!-- Qualify procurement policy reference in audit procurement audit; planned design only, no implementation claimed. -->

# Ownership

This file owns procurement policy reference administrative evidence status, stable source links and retained decisions in audit procurement audit.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Maintain the source owner’s lifecycle distinctions. A plan, recorded movement, cash observation and final authorization are not interchangeable. Audit verifies them without rewriting or settling source records. Procurement policy reference retains qualified owner, subject, edition, origin, applicable coverage and review result. Evidence known to exist is not automatically sufficient or disclosable. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped procurement audit source references
   ↓
Qualify procurement policy reference in audit procurement audit
   ↓
Authorized audit procurement audit reviewer
~~~

# Scalability

Page by the stable procurement policy reference identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior procurement policy reference readback state unchanged. Never infer a pass.

# Serialization

Version `AuditSubject`, `SourceOwner`, `AssertionId`, `MovementOrEventRef`, `EvidenceRevision`, `Observation`, `Currency`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** Extend [M](../../AUDIT-ACCEPTANCE-150.md#m) with this independently seeded, synthetic Audit assertion:

A procurement observation applies under R1; R2 now supersedes R1. Historical assessment retains R1; an updated conclusion requires the newly applicable edition.

Record the frozen scope, original owner evidence and observed disposition. Audit must not mutate the source records, make payments, or post adjustments.
