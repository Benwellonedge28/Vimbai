<!-- Qualify termination authority in human resources separation / termination; planned design only, no implementation claimed. -->

# Ownership

This file owns termination authority administrative evidence status, stable source links and retained decisions in human resources separation / termination.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Require independent qualified current decision and authorized human actor; no automatic employment outcome. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped separation / termination source references
   ↓
Qualify termination authority in human resources separation / termination
   ↓
Authorized human resources separation / termination reviewer
~~~

# Scalability

Page by the stable termination authority identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior termination authority readback state unchanged. Never infer a pass.

# Serialization

Use versioned exact native values and canonical scope, evidence and revision links. Minimize disclosed information.

# Testing

**Proposed; NotRun.** Original per-file HD84-13: Record exit effective date while revocation and final payroll are still awaiting owner receipts. Expected: Keep separation, access removal and settlement distinct and block unauthorized future admission. At Rev176 A, verify the exact termination authority evidence and independent status. Two workers with the same display name in different Books remain distinct. A reassignment uses a new effective interval without modifying prior department or job history.
