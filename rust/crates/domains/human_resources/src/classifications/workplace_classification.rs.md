<!-- Qualify workplace classification in human resources classifications; planned design only, no implementation claimed. -->

# Ownership

This file owns workplace classification administrative evidence status, stable source links and retained decisions in human resources classifications.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Separate person, employment relationship, assignment, position and department IDs. Renaming or replacing an assignment preserves historical records. A workforce record does not create a login, permission, standing contract or payroll result. Keep workplace classification versioned and independently qualified. Reject conflicting alias or incompatible basis, without rewriting authoritative legacy records. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped classifications source references
   ↓
Qualify workplace classification in human resources classifications
   ↓
Authorized human resources classifications reviewer
~~~

# Scalability

Page by the stable workplace classification identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior workplace classification readback state unchanged. Never infer a pass.

# Serialization

Version `TenantId`, `WorkerId`, `EmploymentId`, `AssignmentId`, `EffectivePeriod`, `PositionRef`, `DecisionRef`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** At Rev176 A, verify the exact workplace classification evidence and independent status. Two workers with the same display name in different Books remain distinct. A reassignment uses a new effective interval without modifying prior department or job history.
