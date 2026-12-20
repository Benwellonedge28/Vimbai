<!-- Qualify employee expense reference in human resources integration / payables; planned design only, no implementation claimed. -->

# Ownership

This file owns employee expense reference administrative evidence status, stable source links and retained decisions in human resources integration / payables.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. A handoff preserves owner identity, subject scope, exact source revision and typed lifecycle evidence; employment, permission, money and posting are independently qualified. An approved claim does not establish settlement or a remaining balance. For employee expense reference, preserve approved term and amount evidence, and defer monetary calculation, recognition and payment status to each responsible owner. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped integration / payables source references
   ↓
Qualify employee expense reference in human resources integration / payables
   ↓
Authorized human resources integration / payables reviewer
~~~

# Scalability

Page by the stable employee expense reference identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior employee expense reference readback state unchanged. Never infer a pass.

# Serialization

Version `BookId`, `EmploymentId`, `AssignmentId`, `SourceOwner`, `SourceRef`, `Revision`, `EffectivePeriod`, `QualifiedStatus`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** At Rev176 T, verify the exact employee expense reference evidence and independent status. Verify that a real HR appointment within a synthetic fixture alone does not create an account, run payroll, pay a claimant or post an entry. Independent receipts must match the original subject and approved revision.
