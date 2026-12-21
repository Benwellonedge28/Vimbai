<!-- Qualify termination requirement in human resources separation / termination; planned design only, no implementation claimed. -->

# Ownership

This file owns termination requirement administrative evidence status, stable source links and retained decisions in human resources separation / termination.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Separate requested departure, approved effective date, handover, independent access revocation, payroll settlement and retained history. Never remove past work or reactivate access on correcting an employment date; no automatic employment decision. Carry termination requirement as an explicit scoped element of the separation / termination contract. Retain declared source and distinction between requested, approved, accepted and incomplete. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped separation / termination source references
   ↓
Qualify termination requirement in human resources separation / termination
   ↓
Authorized human resources separation / termination reviewer
~~~

# Scalability

Page by the stable termination requirement identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior termination requirement readback state unchanged. Never infer a pass.

# Serialization

Version `CaseId`, `EmploymentId`, `TransitionRef`, `EffectiveAt`, `ReceiptRef`, `AuthorityRevision`, `Status`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** At Rev176 H, verify the exact termination requirement evidence and independent status. A resignation is acknowledged for a future date. The acknowledgment neither revokes access nor creates final pay. On actual exit, require separate access and settlement receipts, preserving prior working records.
