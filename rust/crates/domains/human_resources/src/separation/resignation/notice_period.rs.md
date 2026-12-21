<!-- Qualify notice period in human resources separation / resignation; planned design only, no implementation claimed. -->

# Ownership

This file owns notice period administrative evidence status, stable source links and retained decisions in human resources separation / resignation.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Separate requested departure, approved effective date, handover, independent access revocation, payroll settlement and retained history. Never remove past work or reactivate access on correcting an employment date; no automatic employment decision. Preserve the applicable effective interval and owner edition for notice period; new review must not rewrite earlier employment, eligibility or payroll history. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped separation / resignation source references
   ↓
Qualify notice period in human resources separation / resignation
   ↓
Authorized human resources separation / resignation reviewer
~~~

# Scalability

Page by the stable notice period identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior notice period readback state unchanged. Never infer a pass.

# Serialization

Version `CaseId`, `EmploymentId`, `TransitionRef`, `EffectiveAt`, `ReceiptRef`, `AuthorityRevision`, `Status`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** At Rev176 H, verify the exact notice period evidence and independent status. A resignation is acknowledged for a future date. The acknowledgment neither revokes access nor creates final pay. On actual exit, require separate access and settlement receipts, preserving prior working records.
