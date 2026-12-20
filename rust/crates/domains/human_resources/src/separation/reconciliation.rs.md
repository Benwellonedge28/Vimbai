<!-- Qualify reconciliation in human resources separation; planned design only, no implementation claimed. -->

# Ownership

This file owns reconciliation administrative evidence status, stable source links and retained decisions in human resources separation.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Verify exact employment and any owner-confirmation references at defined cut, with incomplete evidence explicit. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped separation source references
   ↓
Qualify reconciliation in human resources separation
   ↓
Authorized human resources separation reviewer
~~~

# Scalability

Page by the stable reconciliation identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior reconciliation readback state unchanged. Never infer a pass.

# Serialization

Use versioned exact native values and canonical scope, evidence and revision links. Minimize disclosed information.

# Testing

**Proposed; NotRun.** Original per-file HD84-12: Restore equal headcounts or amounts after swapping worker or department IDs. Expected: Reject activation and preserve original authorized historical reads. HD84-13 (NotRun): Record exit effective date while revocation and final payroll are still awaiting owner receipts. Expected: Keep separation, access removal and settlement distinct and block unauthorized future admission. At Rev176 Q, verify the exact reconciliation evidence and independent status. An approval names worker W1 and assignment A1, but matching hours on assignment A2 remain unapproved; an equal aggregate does not qualify reconciliation.
