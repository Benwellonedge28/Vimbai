<!-- Qualify approved budget reference in human resources integration / budgeting; planned design only, no implementation claimed. -->

# Ownership

This file owns approved budget reference administrative evidence status, stable source links and retained decisions in human resources integration / budgeting.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. A handoff preserves owner identity, subject scope, exact source revision and typed lifecycle evidence; employment, permission, money and posting are independently qualified. Budget capacity does not create an appointment or authorize use of funds. Approved budget reference retains original owner, source revision and outcome state; evidence from another worker, employer, assignment or benefit interval cannot substitute. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped integration / budgeting source references
   ↓
Qualify approved budget reference in human resources integration / budgeting
   ↓
Authorized human resources integration / budgeting reviewer
~~~

# Scalability

Page by the stable approved budget reference identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior approved budget reference readback state unchanged. Never infer a pass.

# Serialization

Version `BookId`, `EmploymentId`, `AssignmentId`, `SourceOwner`, `SourceRef`, `Revision`, `EffectivePeriod`, `QualifiedStatus`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** At Rev176 T, verify the exact approved budget reference evidence and independent status. Verify that a real HR appointment within a synthetic fixture alone does not create an account, run payroll, pay a claimant or post an entry. Independent receipts must match the original subject and approved revision.
