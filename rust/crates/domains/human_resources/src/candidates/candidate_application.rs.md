<!-- Qualify candidate application in human resources candidates; planned design only, no implementation claimed. -->

# Ownership

This file owns candidate application administrative evidence status, stable source links and retained decisions in human resources candidates.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Bind exact vacancy and submission edition, preserving received and withdrawn distinctly. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped candidates source references
   ↓
Qualify candidate application in human resources candidates
   ↓
Authorized human resources candidates reviewer
~~~

# Scalability

Page by the stable candidate application identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior candidate application readback state unchanged. Never infer a pass.

# Serialization

Use versioned exact native values and canonical scope, evidence and revision links. Minimize disclosed information.

# Testing

**Proposed; NotRun.** Original per-file HD84-01: Approve a vacancy and receive a candidate application; no offer is accepted. Expected: Do not create an employee, grant access or register a payroll recipient. HD84-02 (NotRun): Candidate withdraws consent before a pending document disclosure. Expected: Block new disclosure and processing outside separately evidenced retention obligations; preserve minimal audit facts. At Rev176 A, verify the exact candidate application evidence and independent status. Two workers with the same display name in different Books remain distinct. A reassignment uses a new effective interval without modifying prior department or job history.
