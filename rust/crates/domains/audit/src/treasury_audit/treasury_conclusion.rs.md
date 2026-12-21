<!-- Qualify treasury conclusion in audit treasury audit; planned design only, no implementation claimed. -->

# Ownership

This file owns treasury conclusion administrative evidence status, stable source links and retained decisions in audit treasury audit.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Maintain the source owner’s lifecycle distinctions. A plan, recorded movement, cash observation and final authorization are not interchangeable. Audit verifies them without rewriting or settling source records. Keep treasury conclusion scoped to the named procedure and assertion; NotRun, incomplete and verified negative outcomes are separate states. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped treasury audit source references
   ↓
Qualify treasury conclusion in audit treasury audit
   ↓
Authorized audit treasury audit reviewer
~~~

# Scalability

Page by the stable treasury conclusion identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior treasury conclusion readback state unchanged. Never infer a pass.

# Serialization

Version `AuditSubject`, `SourceOwner`, `AssertionId`, `MovementOrEventRef`, `EvidenceRevision`, `Observation`, `Currency`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

**Proposed; NotRun.** Extend [M](../../AUDIT-ACCEPTANCE-150.md#m) with this independently seeded, synthetic Audit assertion:

Approve draft R1 and then link materially different evidence on R2. Keep R2 unissued until independently reviewed; R1 approval does not carry.

Record the frozen scope, original owner evidence and observed disposition. Audit must not mutate the source records, make payments, or post adjustments.
