<!-- Qualify attendance integrity control in human resources controls; planned design only, no implementation claimed. -->

# Ownership

This file owns attendance integrity control administrative evidence status, stable source links and retained decisions in human resources controls.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Record approval and evidence separately; never infer execution, legal applicability or compliance from a response or matching aggregate alone. A policy change preserves historical provenance and does not confer Book access. Attendance integrity control retains original owner, source revision and outcome state; evidence from another worker, employer, assignment or benefit interval cannot substitute. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped controls source references
   ↓
Qualify attendance integrity control in human resources controls
   ↓
Authorized human resources controls reviewer
~~~

# Scalability

Page by the stable attendance integrity control identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior attendance integrity control readback state unchanged. Never infer a pass.

# Serialization

Version `PolicyId`, `Edition`, `Scope`, `DecisionRef`, `ReceiptRef`, `EffectiveTime`, `VerificationStatus`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** At Rev176 Q, verify the exact attendance integrity control evidence and independent status. An approval names worker W1 and assignment A1, but matching hours on assignment A2 remain unapproved; an equal aggregate does not qualify reconciliation.
