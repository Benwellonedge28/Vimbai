<!-- Qualify segregation of duties in pensions workflows; planned design only, no implementation claimed. -->

# Ownership

This file owns segregation of duties administrative evidence status, stable source links and retained decisions in pensions workflows.

# Does not own

This file does not own grant issuance, real personnel or financial decisions, external actions, source-owner mutation, payments, Accounting recognition or Ledger posting.

# Invariants

Administrative evidence/readback only. Recheck approved recipient, period and content version at issue and delivery; projections and verified statement facts remain labeled. For segregation of duties, pin the workflows record and its effective interval. Linked reference or upstream status does not advance a downstream state without its owner evidence. Keep evidence lineage and effects distinct.

# Integration

~~~text
Qualified scoped workflows source references
   ↓
Qualify segregation of duties in pensions workflows
   ↓
Authorized pensions workflows reviewer
~~~

# Scalability

Page by the stable segregation of duties identity and owner cut; retain explicit incomplete status within resource budgets.

# Determinism

Freeze effective and recorded times, scope and evidence revisions; replays use original operation identity.

# Resource safety

Use safe Rust contracts, purpose-limited references and current viewer scope. Do not disclose protected metadata or move money.

# Errors

MissingEvidence, ScopeMismatch or OutcomeUnknown leaves prior segregation of duties readback state unchanged. Never infer a pass.

# Serialization

Version `report_revision`, `access_decision_ref`, `approval_ref`, `delivery_receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At Rev176 P07, verify the exact segregation of duties evidence and independent status. A beneficiary was authorized at report generation but is revoked before delivery; do not disclose report bytes or metadata, and retain the original review evidence.
