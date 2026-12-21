<!-- Qualify investigation reference in pensions operations; planned design only, no implementation claimed. -->

# Ownership

This file owns investigation reference administrative evidence status, stable source links and retained decisions in pensions operations.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Recheck approved recipient, period and content version at issue and delivery; projections and verified statement facts remain labeled. For investigation reference, pin the operations record and its effective interval. Linked reference or upstream status does not advance a downstream state without its owner evidence. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped operations source references
   ↓
Qualify investigation reference in pensions operations
   ↓
Authorized pensions operations reviewer
~~~

# Scalability

Page by the stable investigation reference identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior investigation reference readback state unchanged. Never infer a pass.

# Serialization

Version `report_revision`, `access_decision_ref`, `approval_ref`, `delivery_receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At Rev176 P07, verify the exact investigation reference evidence and independent status. A beneficiary was authorized at report generation but is revoked before delivery; do not disclose report bytes or metadata, and retain the original review evidence.
