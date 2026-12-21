<!-- Qualify verification in human resources recruitment; planned design only, no implementation claimed. -->

# Ownership

This file owns verification administrative evidence status, stable source links and retained decisions in human resources recruitment.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Check current scope, authorized criteria and exact approval before asserting admitted scope. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped recruitment source references
   ↓
Qualify verification in human resources recruitment
   ↓
Authorized human resources recruitment reviewer
~~~

# Scalability

Page by the stable verification identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior verification readback state unchanged. Never infer a pass.

# Serialization

Use versioned exact native values and canonical scope, evidence and revision links. Minimize disclosed information.

# Testing

**Proposed; NotRun.** Original per-file HD84-01: Approve a vacancy and receive a candidate application; no offer is accepted. Expected: Do not create an employee, grant access or register a payroll recipient. HD84-03 (NotRun): Accept employment offer A, then revise pay in offer B and reuse A's acceptance. Expected: Reject reuse; retain A's acceptance record and require separately qualified acceptance of B. At Rev176 B, verify the exact verification evidence and independent status. An offer is accepted before its start date; the application can advance but no active job, pay line or Book access is created. An unauthorized reviewer cannot see private references.
