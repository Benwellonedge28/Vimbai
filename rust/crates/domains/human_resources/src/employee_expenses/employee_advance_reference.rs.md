<!-- Qualify employee advance reference in human resources employee expenses; planned design only, no implementation claimed. -->

# Ownership

This file owns employee advance reference administrative evidence status, stable source links and retained decisions in human resources employee expenses.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. HR owns approved source facts and eligibility. Payroll calculates pay; Accounting recognizes, Ledger Services proves posting. Exact units and currency survive handoff. An offer, expense claim or earned allowance is not a disbursement. Employee advance reference retains original owner, source revision and outcome state; evidence from another worker, employer, assignment or benefit interval cannot substitute. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped employee expenses source references
   ↓
Qualify employee advance reference in human resources employee expenses
   ↓
Authorized human resources employee expenses reviewer
~~~

# Scalability

Page by the stable employee advance reference identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior employee advance reference readback state unchanged. Never infer a pass.

# Serialization

Version `WorkerId`, `TermRevision`, `ApprovedTime`, `OperationId`, `Currency`, `PolicyEdition`, `PayrollSnapshot`, `AdjustmentRef`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** At Rev176 G, verify the exact employee advance reference evidence and independent status. Booked hours rise from 24 to 26 at USD 10/hour after close. Keep USD 240 gross unchanged in the original run and request a separate USD 20 gross adjustment through Payroll. Neither request proves settlement or posting.
