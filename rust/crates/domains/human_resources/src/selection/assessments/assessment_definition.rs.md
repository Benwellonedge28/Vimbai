<!-- Qualify assessment definition in human resources selection / assessments; planned design only, no implementation claimed. -->

# Ownership

This file owns assessment definition administrative evidence status, stable source links and retained decisions in human resources selection / assessments.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Pin approved assessment scope and revision to support comparable human judgments. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped selection / assessments source references
   ↓
Qualify assessment definition in human resources selection / assessments
   ↓
Authorized human resources selection / assessments reviewer
~~~

# Scalability

Page by the stable assessment definition identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior assessment definition readback state unchanged. Never infer a pass.

# Serialization

Use versioned exact native values and canonical scope, evidence and revision links. Minimize disclosed information.

# Testing

**Proposed; NotRun.** Original per-file HD84-01: Approve a vacancy and receive a candidate application; no offer is accepted. Expected: Do not create an employee, grant access or register a payroll recipient. HD84-03 (NotRun): Accept employment offer A, then revise pay in offer B and reuse A's acceptance. Expected: Reject reuse; retain A's acceptance record and require separately qualified acceptance of B. At Rev176 A, verify the exact assessment definition evidence and independent status. Two workers with the same display name in different Books remain distinct. A reassignment uses a new effective interval without modifying prior department or job history.
