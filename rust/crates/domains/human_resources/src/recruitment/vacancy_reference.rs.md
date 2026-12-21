<!-- Qualify vacancy reference in human resources recruitment; planned design only, no implementation claimed. -->

# Ownership

This file owns vacancy reference administrative evidence status, stable source links and retained decisions in human resources recruitment.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Bind approved scope and exact open revision; superseded offer or criteria cannot be treated as current. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped recruitment source references
   ↓
Qualify vacancy reference in human resources recruitment
   ↓
Authorized human resources recruitment reviewer
~~~

# Scalability

Page by the stable vacancy reference identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior vacancy reference readback state unchanged. Never infer a pass.

# Serialization

Use versioned exact native values and canonical scope, evidence and revision links. Minimize disclosed information.

# Testing

**Proposed; NotRun.** Original per-file HD84-01: Approve a vacancy and receive a candidate application; no offer is accepted. Expected: Do not create an employee, grant access or register a payroll recipient. HD84-03 (NotRun): Accept employment offer A, then revise pay in offer B and reuse A's acceptance. Expected: Reject reuse; retain A's acceptance record and require separately qualified acceptance of B. At Rev176 P, verify the exact vacancy reference evidence and independent status. A forecast calls for 11 filled positions while 9 appointments are qualified. Report 9 observed and 2 projected gap; missing attendance does not mean absence or cause adverse action.
