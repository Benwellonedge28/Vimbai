<!-- Qualify workforce service requirement in human resources integration / procurement; planned design only, no implementation claimed. -->

# Ownership

This file owns workforce service requirement administrative evidence status, stable source links and retained decisions in human resources integration / procurement.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. A handoff preserves owner identity, subject scope, exact source revision and typed lifecycle evidence; employment, permission, money and posting are independently qualified. A workforce demand or approvals record is not a purchase or contract award. Carry workforce service requirement as an explicit scoped element of the integration / procurement contract. Retain declared source and distinction between requested, approved, accepted and incomplete. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped integration / procurement source references
   ↓
Qualify workforce service requirement in human resources integration / procurement
   ↓
Authorized human resources integration / procurement reviewer
~~~

# Scalability

Page by the stable workforce service requirement identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior workforce service requirement readback state unchanged. Never infer a pass.

# Serialization

Version `BookId`, `EmploymentId`, `AssignmentId`, `SourceOwner`, `SourceRef`, `Revision`, `EffectivePeriod`, `QualifiedStatus`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** At Rev176 T, verify the exact workforce service requirement evidence and independent status. Verify that a real HR appointment within a synthetic fixture alone does not create an account, run payroll, pay a claimant or post an entry. Independent receipts must match the original subject and approved revision.
