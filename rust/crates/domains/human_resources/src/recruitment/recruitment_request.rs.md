<!-- Qualify recruitment request in human resources recruitment; planned design only, no implementation claimed. -->

# Ownership

This file owns recruitment request administrative evidence status, stable source links and retained decisions in human resources recruitment.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Record authorized requested opening and requirements without publishing or beginning employment. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped recruitment source references
   ↓
Qualify recruitment request in human resources recruitment
   ↓
Authorized human resources recruitment reviewer
~~~

# Scalability

Page by the stable recruitment request identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior recruitment request readback state unchanged. Never infer a pass.

# Serialization

Use versioned exact native values and canonical scope, evidence and revision links. Minimize disclosed information.

# Testing

**Proposed; NotRun.** Original per-file HD84-01: Approve a vacancy and receive a candidate application; no offer is accepted. Expected: Do not create an employee, grant access or register a payroll recipient. At Rev176 B, verify the exact recruitment request evidence and independent status. An offer is accepted before its start date; the application can advance but no active job, pay line or Book access is created. An unauthorized reviewer cannot see private references.
